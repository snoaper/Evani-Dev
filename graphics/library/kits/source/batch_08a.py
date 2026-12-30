"""Batch 8: the old west, pirate cove, classroom and laboratory, parties, winter holidays."""
from kit08 import *  # noqa: F401,F403

WE = 'open-world-crime-sandbox open-world-adventure cover-shooter'


# ---- old west
@asset('buildings', 'saloon-western-front', WE+' tycoon', 'wild west frontier bar')
def _():
    w, tr, dk = 'wood#a8784a', 'wood#6a3f26', 'walnut'
    boards(8.4, 2.6, 9, .12, (0, -3.2, .2), 'driftwood', along='x', wob=.004)
    box(8.3, 2.5, .2, (0, -3.2, 0), dk); box(7.6, 5.7, .32, (0, .6, 0), 'stone', b=.03); box(7.5, 5.5, 5.4, (0, .6, .3), 'wood#7a5230', b=.01)
    with tone(.3):
        for i in range(19):
            box(7.62, .05, .3, (0, -2.17, .32+i*.29), w, (6, 0, 0), b=.004)
        for s in sides():
            for i in range(19):
                box(.05, 5.6, .3, (s*3.77, .6, .32+i*.29), w, (0, s*6, 0), b=.004)
    [box(.16, .16, 5.6, (s*3.78, y, .3), tr) for s in sides() for y in (-2.18, 3.4)]
    # false front with a boarded face, cornice, brackets and a bulb-lit sign
    boards(8.0, 1.75, 6, .12, (0, -2.25, 5.75), 'wood#8a5a34', vert=True, wob=.002, amount=.25)
    extr(spline([(-1.9, 0), (-1.75, .35), (-1.1, .5), (-.6, .95), (0, 1.05), (.6, .95), (1.1, .5), (1.75, .35), (1.9, 0)], 4), .16, (0, -2.24, 7.5), 'wood#8a5a34'); extr(star(5, .26, .11), .06, (0, -2.36, 8.0), 'brass')
    for z, d, h in ((7.46, .5, .1), (7.56, .62, .07), (5.7, .36, .1)):
        box(8.3+d*.3, d, h, (0, -2.25, z), tr)
    [extr([(0, 0), (.22, .34), (.22, .42), (0, .42)], .1, (-3.9+i*.78, -2.33, 7.04), tr, 'yz', rot=(0, 0, 180)) for i in range(11)]
    box(5.2, .08, 1.2, (0, -2.36, 6.02), 'paint#7a2418', b=.02); [box(5.36 if i < 2 else .1, .12, .1 if i < 2 else 1.3, ((0, 0, -2.66, 2.66)[i], -2.38, (5.95, 7.2, 5.97, 5.97)[i]), 'brass') for i in range(4)]
    sign('SALOON', .78, (0, -2.44, 6.22), 'paint#f0cf72', serif=True, edge='paint#2a1410', t=.07, wide=1.05)
    # balcony, posts, turned rail and shingled awning
    boards(8.4, 2.1, 8, .07, (0, -3.35, 3.2), 'driftwood', wob=.004); [box(.1, 2.1, .14, (-4+i*1.0, -3.35, 3.06), tr) for i in range(9)]; box(8.4, .1, .2, (0, -4.36, 3.05), tr)
    for x in (-4, -1.45, 1.45, 4):
        for z, h in ((.32, 2.75), (3.27, 2.08)):
            box(.2, .2, .3, (x, -4.2, z), tr); lathe([(.08, 0), (.095, .05), (.07, .12), (.075, h*.5), (.065, h-.6), (.09, h-.5), (.09, h-.42), (.07, h-.36)], (x, -4.2, z+.3), tr, 14); box(.19, .19, .12, (x, -4.2, z+h-.06), tr)
            for s in sides():
                if abs(x+s*.4) < 4.2:
                    extr(spline([(0, 0), (.1, .3), (.42, .42), (.42, .5), (0, .5)], 3, True), .06, (x+s*.09, -4.2, z+h-.45), tr, rot=(0, 0, 0 if s > 0 else 180))
    for z in (3.42, 4.08):
        box(8.0, .08, .07, (0, -4.2, z), tr); [box(.07, 1.85, .07, (s*4, -3.25, z), tr) for s in sides()]
    for i in range(34):
        x = -3.85+i*7.7/33
        if min(abs(x-q) for q in (-1.45, 1.45)) > .12:
            lathe([(.02, 0), (.032, .1), (.018, .2), (.034, .33), (.018, .5), (.026, .6)], (x, -4.2, 3.49), 'wood#c9b088', 8)
    with tone(.35):
        for r in range(5):
            for i in range(28):
                y0 = -4.55+r*.47
                box(.295, .56, .03, (-4.13+i*.306+(r % 2)*.05, y0+.25, 5.42+r*.105), 'wood#7a6654', (12.5, 0, 0), b=.004)
    # windows with curtains, doors, batwings
    for x in (-2.5, 2.5):
        window(1.3, 1.5, (x, -2.2, 1.0), lit='glow#ffd890*.5', bars=(2, 2), frame='wood#e2d6bc'); window(1.0, 1.4, (x, -2.2, 3.75), bars=(1, 1), frame='wood#e2d6bc'); box(1.6, .2, .08, (x, -2.26, 2.55), tr); box(1.3, .18, .07, (x, -2.26, 5.2), tr)
        [box(.34, .05, 1.42, (x+s*.72, -2.24, 3.74), 'paint#3f5a4a') for s in sides()]; [box(.27, .02, .05, (x+s*.72, -2.27, 3.85+i*.1), 'paint#4a6a56', (30, 0, 0)) for s in sides() for i in range(12)]
    box(1.55, .06, 2.4, (0, -2.215, .32), 'black', b=0); [box(.16, .2, 2.5, (s*.86, -2.25, .32), tr) for s in sides()]; box(1.95, .24, .18, (0, -2.26, 2.78), tr); door(1.0, 1.9, (0, -2.2, 3.28), m='walnut', frame='wood#e2d6bc')
    for s in sides():
        with node('door_l' if s > 0 else 'door_r', s*.76, -2.32, .85):
            for x in (.05, .67):
                box(.09, .06, 1.12, (-s*x, 0, 0), 'mahogany')
            for z in (0, .52, 1.0):
                box(.54, .055, .1, (-s*.36, 0, z), 'mahogany')
            [box(.52, .045, .05, (-s*.36, 0, .12+i*.057+(.06 if i > 6 else 0)), w, (28, 0, 0), b=.004) for i in range(14)]
            tube([(-s*.02, 0, 1.12), (-s*.36, 0, 1.26), (-s*.7, 0, 1.1)], .04, 'mahogany', 8); [cyl(.03, .1, (0, 0, z), 'brass', seg=10) for z in (.1, .9)]
    barrel(.3, .82, (-3.35, -3.1, .32)); barrel(.3, .82, (3.4, -2.9, .32)); boards(1.5, .4, 3, .05, (-2.35, -2.75, .8), 'driftwood'); [box(.07, .36, .48, (-2.35+s*.6, -2.75, .32), 'driftwood') for s in sides()]
    for s in sides():
        lamp(.4, (s*1.15, -2.55, 2.1), 'blackiron'); tube([(s*1.15, -2.24, 2.42), (s*1.15, -2.4, 2.6), (s*1.15, -2.55, 2.5)], .015, 'blackiron', 6)
    [box(1.8, .32, .11*(2-i), (0, -4.68-.3*i, 0), 'driftwood') for i in range(2)]


@asset('vehicles', 'stagecoach-western', WE, 'carriage wagon horse drawn')
def _():
    r, g, y_ = 'paint#8a2a22', 'paint#d8a040', 'wood#d8a040'
    for y, q in ((-1.4, .5), (1.2, .65)):
        for s in sides():
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*.95, y, q):
                cartwheel(q, .08, m=y_, spokes=12); [bolt((s*.05, q*.86*math.cos(a), q*.86*math.sin(a)), .012, 'x', s=s) for a in np.arange(12)*TAU/12+.26]
        cyl(.045, 1.9, (0, y, q), 'iron', axis='x'); box(1.3, .12, .12, (0, y, q-.02), y_)
        for s in sides():
            for i in range(4):
                tube([(s*.5, y-.42+.05*i, q+.24-.028*i), (s*.5, y, q+.12-.028*i), (s*.5, y+.42-.05*i, q+.24-.028*i)], .013, 'iron', 6, 4)
            cyl(.05, .03, (s*.5, y, q+.06), 'iron', axis='x')
    [beam((s*.42, -1.55, .8), (s*.42, 1.6, .8), .08, .1, y_) for s in sides()]; [tube([(s*.42, -1.5, .86), (s*.42, 0, .7), (s*.42, 1.5, .9)], .035, 'leather#3a2218', 8, 5, flat=1.6) for s in sides()]
    o = spline([(-1.0, 1.15), (-.75, .86), (0, .8), (.75, .86), (1.0, 1.15), (1.08, 1.7), (1.02, 2.2), (-1.02, 2.2), (-1.08, 1.7)], 4, True)
    extr(o, 1.42, m=r, plane='yz', b=.05)
    for s in sides():
        tube([(s*.715, y, z) for y, z in o], .014, g, 6, 0, True)
        dz = spline([(-.26, 0), (-.29, .4), (-.27, 1.18), (.27, 1.18), (.29, .4), (.26, 0)], 2)
        extr(dz, .035, (s*.72, 0, .95), 'paint#9c3428', 'yz', b=.01); tube([(s*.742, y, z+.95) for y, z in dz], .008, g, 5, 0, True)
        for y in (-.64, 0, .64):
            box(.034, .4, .5, (s*.73, y, 1.56), 'gloss#1c2830', b=.004); [box(.035, .04, .56, (s*.735, y+t*.21, 1.53), y_) for t in sides()]; [box(.035, .44, .04, (s*.735, y, z), y_) for z in (1.52, 2.06)]
            sheet(lambda u, v, y=y: (s*.745+s*.012*math.sin(u*16), y-.19+.38*u, 2.05-.2*v), 14, 3, 'leather#5a3a22', .008)
        extr(spline([(-.2, 0), (0, -.06), (.2, 0), (.24, .14), (0, .2), (-.24, .14)], 4, True), .014, (s*.75, 0, 1.18), g, 'yz'); lathe([(0, 0), (.014, .01), (.014, .05), (.026, .06), (0, .075)], (s*.74, .2, 1.45), 'brass', 12, (0, s*90, 0))
        lamp(.34, (s*.84, -.98, 1.5), 'brass'); rod((s*.72, -.95, 1.62), (s*.84, -.98, 1.62), .014, 'brass'); box(.16, .3, .02, (s*.82, 0, .62), 'iron'); [rod((s*.68, y, .85), (s*.82, y, .63), .012, 'iron') for y in (-.12, .12)]
        for y in (-1, 1):
            tube([(s*.44, y*1.45, .85), (s*.5, y*1.35, 1.1), (s*.6, y*1.02, 1.15)], .016, 'iron', 7)
    box(1.62, 2.5, .07, (0, 0, 2.2), 'leather#241a16', b=.03); [box(1.5, .04, .03, (0, -1.0+i*.5, 2.27), 'oak') for i in range(5)]
    rail([(-.72, -1.12, 2.27), (.72, -1.12, 2.27), (.72, 1.12, 2.27), (-.72, 1.12, 2.27), (-.72, -1.12, 2.27)], .013, 15, .22, 'brass')
    # driver's bench, footboard, brake, pole with harness bars
    for z, y, rx, d in ((1.6, -1.36, 0, .46), (1.68, -1.1, 78, .42)):
        with at(0, y, z, (rx, 0, 0)):
            box(1.28, d, .1, m='leather#4a2a1a', b=.04); [ball(.018, (-.48+i*.24, t*d*.25, .1), 'brass', s=(1, 1, .4), seg=9, rows=5) for i in range(5) for t in sides()]
    box(1.3, .5, .05, (0, -1.36, 1.54), 'walnut'); boards(1.3, .62, 4, .04, (0, -1.72, 1.02), 'walnut', rot=(24, 0, 0)); [beam((s*.55, -1.05, 1.1), (s*.55, -1.75, 1.0), .05, .06, 'iron') for s in sides()]
    tube([(.72, -1.25, 1.1), (.75, -1.35, 1.6), (.74, -1.42, 1.95)], .016, 'iron', 7); ball(.03, (.74, -1.42, 1.95), 'walnut')
    beam((0, -1.5, .6), (0, -3.6, .58), .09, .1, y_); cyl(.06, .12, (0, -3.58, .58), 'iron', axis='y', seg=12); torus(.05, .012, (0, -3.68, .58), 'iron', axis='x', seg=14, seg2=6)
    beam((-.75, -2.0, .68), (.75, -2.0, .68), .07, .07, y_); [(rod((s*.45-.24, -2.16, .66), (s*.45+.24, -2.16, .66), .025, y_), chain((s*.45, -2.0, .68), (s*.45, -2.16, .66), .05, .008)) for s in sides()]
    # luggage, roped down, and the rear boot
    for (a, b_, h), x, y, m, q in (((.72, .46, .32), -.22, .62, 'leather#5a3a22', 4), ((.52, .4, .28), .32, .08, 'leather#7a5030', -7), ((.46, .4, .22), -.36, -.02, 'cloth#6a7a5a', 5), ((.4, .3, .2), .3, .7, 'leather#3f2a1c', 12)):
        with at(x, y, 2.3, (0, 0, q)):
            box(a, b_, h, m=m, b=.03); [box(.045, b_+.012, h+.012, (t*a*.28, 0, -.004), 'leather#2a1a12', b=.004) for t in sides()]; [box(.05, .012, .05, (t*a*.28, -b_/2-.008, h*.6), 'brass', b=.004) for t in sides()]; tube([(-.07, -b_/2, h*.5), (-.05, -b_/2-.04, h*.5), (.05, -b_/2-.04, h*.5), (.07, -b_/2, h*.5)], .009, 'leather#2a1a12', 6); [box(.04, .04, .04, (t*(a/2-.015), u*(b_/2-.015), h-.03), 'brass', b=.01) for t in sides() for u in sides()]
    cord([(-.72, .3, 2.32), (-.4, .35, 2.64), (.1, .35, 2.63), (.72, .4, 2.32)], .012)
    loft([[(x, y, z) for y, z in ((1.02, .9), (1.5, 1.0), (1.55, 1.3), (1.04, 1.75))] for x in (-.62, .62)], 'leather#3a2218', soft=20); [box(.05, .52, .02, (x, 1.3, 1.56), 'leather#1f1410', (-41, 0, 0)) for x in (-.35, .35)]; [box(.07, .02, .06, (x, 1.5, 1.36), 'brass', (-41, 0, 0)) for x in (-.35, .35)]


@asset('vehicles', 'covered-wagon-pioneer', WE+' survival-crafting', 'prairie schooner frontier')
def _():
    b, k = 'wood~.4#6a8a94', 'oak'
    for y, q in ((-1.1, .5), (1.1, .6)):
        for s in sides():
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*.85, y, q):
                cartwheel(q, .09, spokes=10 if y < 0 else 12); [bolt((s*.056, q*.86*math.cos(a), q*.86*math.sin(a)), .012, 'x', s=s) for a in np.arange(10)*TAU/10+.2]
        cyl(.04, 1.7, (0, y, q), 'iron', axis='x'); box(1.3, .14, .14, (0, y, q-.03), k); box(1.2, .12, .8-q, (0, y, q+.08), k)
    # bed of separate boards, flared sides with iron-strapped stakes
    boards(1.2, 3.5, 7, .05, (0, 0, .78), k, along='y')
    for s in sides():
        with tone(.35):
            for i in range(4):
                box(.035, 3.5, .155, (s*(.6+.03*i), 0, .82+i*.16), b, (0, s*10, 0), b=.004, grain='y')
        for y in (-1.6, -.55, .55, 1.6):
            box(.06, .07, .74, (s*.68, y, .76), 'walnut', (0, s*10, 0)); [bolt((s*(.695+.035*j), y, .9+.2*j), .013, 'x', s=s) for j in range(3)]
        box(.07, 3.56, .05, (s*.735, 0, 1.44), 'walnut')
    with tone(.3):
        for y in (-1.74, 1.74):
            for i in range(3 if y < 0 else 4):
                hull([(x*(.585+.03*(i+d)), y+t*.02, .82+.16*(i+d)-.004*d) for x in sides() for d in (0, 1) for t in sides()], b)
    # canvas stretched over hoops, gathered at both ends
    def cv(u, v):
        y = -1.78+3.56*u
        h = 1-abs(((u*5) % 1)-.5)*2
        e = abs(2*u-1)**10
        a = math.pi*v
        r = .81+.03*(1-h)-.05*h*math.sin(a)
        return (r*(1-.10*e)*math.cos(a), y*(1+.1*math.sin(a)), 1.4+(1.27+.02*(1-h)-.05*h-.12*e)*math.sin(a)+.008*math.sin(u*70+v*9)*(1-math.sin(a)))
    p = sheet(cv, 70, 26, 'canvas#ece2c8', .014); shade(p, np.clip(.72+.5*(p.V[:, 2:]-1.4)/1.0, .72, 1)*[1, .985, .95])
    for i in range(6):
        y = -1.7+i*.68
        tube([(.775*math.cos(t), y*(1+.1*math.sin(t)), 1.38+1.235*math.sin(t)) for t in np.linspace(0, math.pi, 15)], .02, k, 7, 0, flat=1.5)
    for s in sides():
        for i in range(8):
            y = -1.6+i*.457
            cord([(s*.82, y, 1.5), (s*.8, y+.02, 1.42), (s*.755, y, 1.32)], .008); torus(.018, .005, (s*.823, y, 1.5), 'iron', axis='x', seg=10, seg2=5)
    # seat, toolbox, water barrel, bucket, chain and pole
    boards(1.2, .38, 3, .04, (0, -1.45, 1.46), k); box(1.15, .05, .2, (0, -1.72, .84), 'walnut')
    barrel(.17, .52, (.98, -.1, .82), n=12, bulge=1.12); box(.3, .36, .05, (.93, -.1, .77), 'walnut'); [tube([(.76, -.1, z), (.98, -.32, z), (1.2, -.1, z), (.98, .12, z), (.76, -.1, z)], .008, 'iron', 5, 4) for z in (.95, 1.2)]
    box(.3, .7, .3, (-.93, .1, .85), 'walnut'); box(.33, .74, .03, (-.93, .1, 1.15), 'walnut'); [box(.012, .04, .12, (-1.09, .1+t*.2, 1.04), 'iron') for t in sides()]
    with at(-.55, 1.98, .35):
        lathe([(0, 0), (.1, 0), (.13, .22), (.118, .22), (.09, .02), (0, .02)], m='oak', seg=18); [torus(r, .006, (0, 0, z), 'iron', seg=20, seg2=5) for r, z in ((.108, .05), (.126, .18))]; tube([(-.13, 0, .2), (0, 0, .38), (.13, 0, .2)], .006, 'iron', 6, 5)
    rod((-.55, 1.75, .85), (-.55, 1.98, .74), .012, 'iron')
    beam((0, -1.1, .62), (0, -3.4, .56), .1, .1, k); beam((-.6, -2.0, .68), (.6, -2.0, .68), .07, .08, k); [(rod((s*.36-.2, -2.15, .66), (s*.36+.2, -2.15, .66), .024, k), chain((s*.36, -2.0, .68), (s*.36, -2.15, .66), .05, .008)) for s in sides()]; torus(.05, .012, (0, -3.44, .56), 'iron', axis='x', seg=14, seg2=6)
    [beam((s*.4, -.9, .55), (0, -1.9, .58), .06, .07, k) for s in sides()]


@asset('city', 'wanted-poster-board', WE, 'bounty notice sheriff')
def _():
    d = 'driftwood'
    with grime(0, .5):
        for s in sides():
            box(.13, .13, 2.15, (s*.7, 0, 0), d, b=.012); [rock(rand(.1, .16), .12, .09, (s*.7+.13*math.cos(a), .13*math.sin(a), 0), 'stone', sub=2) for a in (0, 1.2, 2.3, 3.6, 4.9)]
            beam((s*.7, .06, 1.6), (s*.7, .3, 2.02), .06, .06, d, (1, 0, 0)); beam((s*.7, -.06, 1.6), (s*.7, -.3, 2.02), .06, .06, d, (1, 0, 0)); tuft(14, .2, .014, .1, at_=(s*.72, -.05, 0))
    boards(1.5, 1.24, 6, .04, (0, -.015, .82), 'wood#8a6a48', vert=True, nails=(-.62, .62), wob=.012); [box(1.6, .08, .07, (0, -.03, z), 'wood#6a4a30') for z in (.75, 2.05)]
    with tone(.45):
        for s in sides():
            for r in range(4):
                for i in range(12):
                    box(.155, .13, .02, (-.88+i*.16+rand(-.006, .006), s*(.33-.085*r), 2.13+.07*r), 'wood#6a4a30', (-s*34, 0, rand(-2, 2)), b=.003)
    box(1.98, .11, .05, (0, 0, 2.355), 'wood#6a4a30', b=.02)
    def bill(x, z, a, name, n, w=.46, h=.66, hat=True, seed=1):
        with at(x, -.052, z, (0, a, 0)):
            # paper curls away from the board at its corners
            f = lambda u, v: ((u-.5)*w, -.004-.016*(abs(2*u-1)**7*abs(2*v-1)**7)*(1+.4*math.sin(seed+u*3))-.003*math.sin(v*9+seed), v*h)
            p = sheet(f, 14, 18, 'paper#e8d5a2', .003); e = np.minimum(np.minimum(p.V[:, 0]-p.V[:, 0].min(), p.V[:, 0].max()-p.V[:, 0]), p.V[:, 2]-p.V[:, 2].min()); shade(p, np.clip(.62+8*e, .62, 1)[:, None]*[1, .97, .9])
            k = w/.46
            sign(name, .075*k, (0, -.009, h*.82), 'black', t=.003, serif=True); [box(w*.8, .003, .005, (0, -.009, h*q), 'black', b=0) for q in (.78, .3)]
            box(w*.56, .004, h*.4, (0, -.008, h*.35), 'paper#c8ac74', b=0)
            with at(0, -.011, h*.35, (0, 0, 0), k):
                extr(spline([(-.11, 0), (-.105, .04), (-.05, .065), (-.03, .08), (.03, .08), (.05, .065), (.105, .04), (.11, 0)], 3), .003, m='paper#3a2c20', b=0)
                ball(.047, (0, 0, .125), 'paper#9a7850', s=(.85, .05, 1.1), seg=18, rows=10)
                if hat:
                    extr(spline([(-.105, .15), (0, .142), (.105, .15), (.05, .168), (.042, .215), (0, .205), (-.042, .215), (-.05, .168)], 3, True), .004, (0, -.002, 0), 'paper#241a12', b=0)
                extr(spline([(-.034, .1), (0, .112), (.034, .1), (.02, .096), (0, .1), (-.02, .096)], 3, True), .004, (0, -.003, 0), 'paper#241a12', b=0); [ball(.006, (s*.018, -.003, .13), 'black', s=(1.2, .2, .7), seg=8, rows=5) for s in sides()]
            sign(n, .085*k, (0, -.009, h*.12), 'paint#8a2a1a', t=.003, serif=True); [box(w*q, .003, .008, (0, -.009, h*z), 'black', b=0) for q, z in ((.6, .06), (.45, .035))]
            [ball(.009, (s*w*.42, -.03, h*.965), 'iron', s=(1, .5, 1), seg=8, rows=5) for s in sides()]
    bill(-.36, 1.06, -3, 'WANTED', '500'); bill(.3, 1.2, 4, 'WANTED', '300', hat=False, seed=4)
    with at(.02, -.05, .9, (0, 8, 0)):
        sheet(lambda u, v: ((u-.5)*.2, -.003-.05*(1-v)**4*u, v*.22), 8, 8, 'paper#d8c08a', .003); [box(.13, .003, .006, (0, -.008, .06+i*.028), 'black', b=0) for i in range(5)]
    lamp(.24, (.98, -.02, 1.52), 'blackiron'); tube([(.76, 0, 1.8), (.9, 0, 1.86), (.98, -.02, 1.76)], .012, 'blackiron', 7)


@asset('city', 'hitching-post-trough', WE, 'horse water western')
def _():
    g = 'paint#3f6a4a'
    with grime(0, .4):
        for s in sides():
            p = tube([(s*1.0, .3, 0), (s*1.01, .31, .5), (s*1.0, .3, 1.16)], [.1, .085, .08], 'bark#7a5a3c', 14, 4); [rock(rand(.1, .17), .13, .09, (s*1.0+.15*math.cos(a), .3+.15*math.sin(a), 0), sub=2) for a in (0, 1.3, 2.6, 3.9, 5.2)]
        [tuft(14, .24, .014, .1, at_=(x, y, 0)) for x, y in ((-1.1, .2), (1.12, .4), (-.75, -.72), (.8, -.15), (1.2, -.6))]
    tube([(-1.3, .3, .95), (-.4, .3, .965), (.4, .3, .94), (1.3, .3, .95)], [.055, .062, .058, .05], 'bark#8a684a', 13, 5)
    for s in sides():
        for i in range(4):
            cord([(s*1.0+.1*math.cos(t), .3+.1*math.sin(t), .86+i*.022) for t in np.arange(12)*TAU/12], .011, closed=True, sm=2)
        cord([(s*.93, .19, .9), (s*1.0, .17, 1.0), (s*1.08, .3, 1.03), (s*1.0, .42, 1.0), (s*.92, .4, .9)], .011)
    for i in range(3):
        cord([(-.42+i*.03, .3+.068*math.cos(t), .955+.068*math.sin(t)) for t in np.arange(10)*TAU/10], .012, closed=True, sm=2)
    cord([(-.36, .235, .95), (-.33, .19, .7), (-.3, .14, .42), (-.22, .08, .2), (-.05, .1, .03), (.1, .16, .014), (.16, .06, .014), (.02, 0, .014), (-.1, .04, .014)], .012)
    # trough of thick boards held by battens, with rippled water
    for s in sides():
        boards(1.84, .42, 3, .045, (0, -.45+s*.245, .1), 'wood#8a6a48', vert=True, wob=.006, amount=.3); [box(.08, .06, .5, (x, -.45+s*.29, .06), 'walnut') for x in (-.7, 0, .7)]; [bolt((x, -.45+s*.32, z), .012, 'y', s=1 if s < 0 else -1) for x in (-.7, 0, .7) for z in (.17, .42)]
        box(.05, .54, .42, (s*.885, -.45, .1), 'wood#7a5c3c'); box(.12, .74, .1, (s*.62, -.45, 0), 'walnut')
    boards(1.76, .46, 3, .04, (0, -.45, .1), 'driftwood', gap=.002); sheet(lambda u, v: ((u-.5)*1.74, -.45+(v-.5)*.46, .4+.004*math.sin(math.hypot((u-.93)*1.74, (v-.5)*.46)*70)*math.exp(-math.hypot((u-.93)*1.74, (v-.5)*.46)*4)), 70, 16, 'liquid#5a8a98', 0)
    [leaf(.05, .03, (x, y, .406), 'leaf#b08a3a', (0, 0, a), droop=.1, t=.0008) for x, y, a in ((-.4, -.4, 20), (.1, -.55, 130), (-.6, -.52, 250))]
    # cast hand pump
    cyl(.1, .03, (1.15, -.45, 0), 'stone', b=.01); lathe([(0, 0), (.075, 0), (.075, .02), (.045, .035), (.036, .08), (.034, .55), (.05, .57), (.05, .6), (.058, .62), (.062, .82), (.066, .83), (.066, .85), (.03, .88), (.022, .92), (0, .925)], (1.15, -.45, .03), g, 20)
    [bolt((1.15+.06*math.cos(a), -.45+.06*math.sin(a), .05), .008) for a in np.arange(4)*TAU/4+.4]; tube([(1.12, -.45, .77), (1.02, -.45, .8), (.93, -.45, .77), (.905, -.45, .66)], [.032, .026, .024, .028], g, 12); lathe([(.02, 0), (.034, 0), (.034, .03), (.02, .03)], (.904, -.45, .64), g, 14)
    tube([(1.15, -.45, .93), (1.15, -.45, 1.02)], .008, 'steel', 7, 0); tube([(1.12, -.45, 1.0), (1.2, -.45, 1.05), (1.34, -.45, .98), (1.46, -.45, .74), (1.5, -.45, .6)], [.012, .014, .012, .012, .017], g, 9); cyl(.012, .05, (1.21, -.45, 1.04), 'steel', axis='y', seg=10); beam((1.18, -.45, .88), (1.21, -.45, 1.04), .03, .014, g, (0, 1, 0))


@asset('tools', 'cowboy-hat-boots', WE+' life-sim', 'clothing western leather')
def _():
    m, d = 'cloth#8a5a34', 'leather#3a2214'
    with at(0, 0, .012):
        def brim(u, v):
            a = u*TAU
            return ((.102+.125*v)*math.cos(a), (.124+.105*v)*math.sin(a), .004+.085*v*v*abs(math.cos(a))**2.4-.018*v*abs(math.sin(a))**3+.002*math.sin(a*5)*v)
        sheet(brim, 60, 9, m, .005); tube([brim(u, 1) for u in np.arange(60)/60], .0045, d, 7, 0, True)
        def crown(u, v):
            a = u*TAU
            z = .135*min(1, v/.62)**.75
            r = 1-.16*min(1, v/.62)**2 if v < .62 else (1-v)/.38*.84
            x, y = .104*r*math.cos(a), .126*r*math.sin(a)
            top = max(0, (v-.45)/.55)
            z -= .04*top*math.exp(-(x/.022)**2)+.026*math.exp(-((abs(x)-.062)/.026)**2-((y+.075)/.045)**2)*top**.5
            x *= 1-.16*math.exp(-((y+.085)/.045)**2)*min(1, v/.5)
            return x, y, z+.004*(v > .6)*(1-top)
        sheet(crown, 56, 20, m, .003)
        with at(s=(.1055, .1275, 1)):
            lathe([(1, .006), (1.022, .008), (1.018, .03), (.995, .032)], m=d, seg=48)
        [ball(.0055, (.1085*math.cos(a), .131*math.sin(a), .019), 'silver', s=(1, 1, 1), seg=8, rows=5) for a in np.arange(26)*TAU/26]; box(.012, .034, .03, (.111, 0, .004), 'silver', b=.004); feather(.12, .03, (.108, .02, .02), (0, -52, 60), ('#5a4030', '#e8e0d0'), bend=.2)
    b, st = '#7a4424', 'cloth#e0b878'
    for s in sides():
        with at(.42+s*.09, 0, 0, (0, 0, s*9)):
            P = [L([(0, .055, .075), (0, .05, .16), (0, .052, .26), (0, .058, .335)], [.042, .046, .056, .06], b), C((0, .062, .055), (0, .01, .07), .036, .038, b, .03), L([(0, .01, .07), (0, -.07, .047), (0, -.13, .034), (0, -.185, .027)], [.04, .039, .032, .011], b, .025), cut(B((0, 0, -.03), (.4, .6, .09), .001), .004), cut(E((0, .06, .37), (.05, .046, .1)), .004), cut(B((0, 0, .41), (.3, .3, .1), .001), .004)]
            fold = lambda V, N: -.0016*np.clip(np.sin(V[:, 2]*150+V[:, 1]*30+1.5*np.sin(V[:, 0]*40)), 0, 1)*np.exp(-((V[:, 2]-.115)/.035)**2)-.001*np.clip(np.sin(V[:, 1]*230), 0, 1)*np.exp(-((V[:, 1]+.07)/.03)**2)*(N[:, 2] > .3)
            def dye(V, N, T):   # dark toe cap and heel counter under a paler shaft
                k = np.clip((V[:, 2]-(.145+.03*np.cos(np.arctan2(V[:, 0], .056-V[:, 1])*4)))/.004, 0, 1)*(V[:, 1] > -.02); e = np.clip(((-.112-9*V[:, 0]**2)-V[:, 1])/.004, 0, 1)
                T = T+(lin('#b0713c')-T)*k[:, None]; T = T+(lin('#3e2013')-T)*e[:, None]; return T*np.clip(.6+.45*np.minimum(V[:, 2]/.09, 1)+.12*ripple(V, 25, 5), .5, 1.08)[:, None]
            sk = sculpt(P, .02, 110, 'leather~.4#ffffff', relief=fold, paint=dye)
            ring_ = lambda a, z: (.06*math.sin(a), .056-.06*math.cos(a), z)
            seam(sk, [ring_(a, .145+.03*math.cos(a*4)) for a in np.arange(56)*TAU/56], .0011, st, closed=True)
            for c0 in range(4):   # nested flame stitching on each face of the shaft
                for k, col in ((1., st), (.72, 'cloth#58b0a8'), (.44, st)):
                    for q in sides():
                        seam(sk, [ring_(c0*TAU/4+q*.62*k*math.sin(math.pi*t)**.8*(1+.4*math.sin(3*math.pi*t)), .185+.02*(1-k)+(.135-.05*(1-k))*t) for t in np.linspace(0, 1, 15)], .0008, col)
            seam(sk, [(x, -.112-9*x*x, .05) for x in np.linspace(-.034, .034, 13)], .0009, st)
            for k in (1., .6):   # toe flower
                for q in sides():
                    seam(sk, [(q*.02*k*math.sin(math.pi*t)*(1+.45*math.sin(3*math.pi*t)), -.105+.075*k*t+.012*(1-k), .075) for t in np.linspace(0, 1, 13)], .0008, st)
            sole = spline([(-.03, .095), (-.036, .06), (-.03, .0), (-.038, -.07), (-.032, -.13), (0, -.195), (.032, -.13), (.038, -.07), (.03, 0), (.036, .06), (.03, .095), (0, .105)], 4, True)
            extr(sole, .009, (0, 0, .012), d, 'xy', b=.003); [box(.062-.002*i, .062-.002*i, .009, (0, .068, .0+i*.009-.009), d, b=.002) for i in range(3)]; cord([(x*.96, y*.985, .0235) for x, y in sole[::2]], .0014, st, 2, True)
            cord([(.061*math.cos(a), .058+.061*math.sin(a), .356-.0*abs(math.sin(a))) for a in np.arange(24)*TAU/24], .0035, 'leather#c89a5a', 2, True)
            for q in sides():
                tube([(q*.0585, .03, .335), (q*.057, .045, .29), (q*.06, .055, .25), (q*.057, .07, .29), (q*.0585, .085, .335)], .0013, st, 5, 4); tube([(q*.0575, .04, .33), (q*.0585, .058, .275), (q*.0575, .076, .33)], .0011, st, 5, 3); tube([(q*.05, .058, .2), (q*.0545, .058, .26)], .0012, st, 5, 0) ; sheet(lambda u, v, q=q: (q*(.0615+.008*math.sin(u*math.pi)), .046+.024*v, .325+.05*math.sin(u*math.pi)), 8, 2, 'leather#c89a5a', .002)
            tube([(-.04, .06, .075), (-.036, .1, .073), (0, .112, .072), (.036, .1, .073), (.04, .06, .075)], .0035, 'silver', 8); rod((0, .112, .072), (0, .145, .076), .0035, 'silver'); extr(star(10, .017, .009), .003, (0, .15, .076), 'silver', 'yz', b=0); sheet(lambda u, v: (.041*math.cos(math.pi*(1+u))*1.0, .03-.045*math.sin(math.pi*u)*.8, .077+.01*v+.022*math.sin(math.pi*u)), 16, 2, 'leather#3a2214', .002)


@asset('tools', 'lasso-rope-coiled', WE, 'cowboy lariat')
def _():
    P = []
    for k in range(6*24):
        t, i = k*TAU/24, k/24
        r, x, y = .17+.012*math.sin(i*2.1)+.004*math.sin(3*t+i), .009*math.cos(i*2.4), .009*math.sin(i*2.4)
        P.append((x+r*math.cos(t), y+r*math.sin(t), .011+.0155*i+.004*math.sin(2*t+i)))
    P += [(.2, .03, .09), (.235, -.02, .05), (.25, -.06, .03)]
    cord(P, .0088, sm=0, pitch=.07)
    lp = [(.25, -.06, .03), (.31, -.085, .011), (.4, -.05, .01), (.45, .04, .01), (.41, .13, .01), (.32, .14, .01), (.268, .07, .012), (.255, -.03, .03)]
    cord(lp, .0088, pitch=.07)
    # honda knot, bound tail and a leather keeper round the coil
    for i in range(5):
        cord([(.252+.018*math.cos(t)-.003*i, -.07+.02*i*.55+.006*math.sin(t)*0, .03+.018*math.sin(t)) for t in np.arange(10)*TAU/10], .0062, closed=True, sm=2)
    cord([(.245, -.05, .03), (.225, -.09, .02), (.2, -.12, .012)], .0085, pitch=.07); [tube([(.2+.02*math.sin(q)*k, -.12-.022*k*math.cos(q), .012-.004*k) for k in (0, 1)], [.003, .001], 'rope', 5, 0) for q in np.linspace(-.9, .9, 8)]
    with at(-.172, 0, .055):
        sheet(lambda u, v: (.03*math.cos(u*TAU), -.014+.028*v, .056*math.sin(u*TAU)), 26, 3, 'leather#5a3420', .003); box(.004, .02, .016, (-.0315, 0, 0), 'brass', c=True); [tube([(-.03, q*.006, -.02), (-.04, q*.012, -.045), (-.045, q*.016, -.052)], [.002, .0015], 'leather#5a3420', 5) for q in sides()]


@asset('tools', 'dynamite-bundle-detonator', WE+' boomer-shooter puzzle-platformer', 'explosive tnt plunger')
def _():
    for i, (x, z) in enumerate(((0, .026), (-.05, .026), (.05, .026), (-.025, .07), (.025, .07))):
        q = .004*math.sin(i*5)
        with tone(.18):
            lathe([(0, -.1), (.019, -.1), (.0235, -.097), (.0238, -.05), (.0236, .05), (.0235, .097), (.019, .1), (0, .1)], (x, q, z), 'paper#c83028', 24, (90, 0, 0))
        [torus(.0205, .0022, (x, q+s*.0985, z), 'paper#8a1f16', axis='y', seg=20, seg2=6) for s in sides()]; [cyl(.0241, .004, (x, q+s*.075, z), 'paper#e8d8b0', axis='y', seg=24) for s in sides()]
        cyl(.006, .012, (x, q-.104, z), 'brass', axis='y', seg=12); cord([(x, q-.108, z), (x*.9, -.135, z+.012+.003*i), (x*.4, -.155, .085+.004*i), (0, -.168, .118)], .0022, pitch=.012)
    for x in (-.025, .025):
        with at(x, 0, .0932, (-90, 0, 90)):
            sign('DANGER', .0125, (0, 0, -.006), 'paper#f0e4c8', t=.0016, w=.0022)
    # cloth tape bands drawn tight round the bundle
    band = spline([(-.0765, .026), (-.05, -.001), (0, -.0015), (.05, -.001), (.0765, .026), (.052, .075), (.025, .0965), (-.025, .0965), (-.052, .075)], 4, True)
    for y in (-.052, .052):
        with at(0, y, 0):
            loft([[(x*k, o, .045+(z-.045)*k) for x, z in band] for o, k in ((-.013, 1.0), (-.012, 1.03), (.012, 1.03), (.013, 1.0))], 'cloth#1c1c1e', soft=40)
    # blasting box: dovetailed wood, brass corners, rack plunger, terminals
    with at(.35, .05, 0):
        for s in sides():
            boards(.2, .2, 3, .012, (0, s*.075, 0) if s < 0 else (0, .087, 0), 'wood#8a6a48', vert=True, gap=.001, wob=0, amount=.2); box(.012, .144, .198, (s*.0932, 0, .001), 'wood#7a5a3a', b=.002)
        box(.21, .18, .014, (0, 0, .2), 'wood#9a7850', b=.004); box(.21, .18, .012, (0, 0, -.004), 'wood#7a5a3a', b=.003)
        for x in sides():
            for y in sides():
                for z in (.004, .186):
                    box(.03, .003, .026, (x*.0875, y*.0905, z), 'brass', b=.001); box(.003, .03, .026, (x*.1025, y*.0765, z), 'brass', b=.001); ball(.003, (x*.088, y*.0925, z+.013), 'darksteel', seg=7, rows=4)
        sign('TNT', .062, (0, -.0835, .085), 'paint#c83028', t=.004, serif=True); sign('DANGER', .02, (0, -.0835, .045), 'paint#1c1a1a', t=.003)
        with node('plunger', 0, 0, .214):
            box(.02, .008, .19, (0, 0, 0), 'steel', b=.001); [box(.004, .009, .004, (.011, 0, .01+i*.0085), 'steel', b=0) for i in range(20)]; lathe([(0, 0), (.02, 0), (.022, .012), (.012, .018), (0, .018)], (0, 0, .18), 'brass', 20)
            lathe([(0, -.085), (.009, -.085), (.013, -.075), (.0155, -.045), (.012, -.012), (.0135, 0), (.012, .012), (.0155, .045), (.013, .075), (.009, .085), (0, .085)], (0, 0, .2), 'oak', 18, axis='x')
        lathe([(.013, 0), (.03, 0), (.03, .004), (.018, .01), (.013, .01)], (0, 0, .214), 'brass', 22)
        for s in sides():
            cyl(.009, .006, (s*.06, -.045, .213), 'black', seg=16); cyl(.0035, .022, (s*.06, -.045, .216), 'brass', seg=10); lathe([(.0036, 0), (.009, 0), (.009, .007), (.0036, .007)], (s*.06, -.045, .225), 'brass', 14, flute=(10, .06)); torus(.0055, .0016, (s*.06, -.045, .2215), 'copper', seg=12, seg2=6)
    for k, (c, s) in enumerate((('#c83028', -1), ('#1f2a4a', 1))):
        tube([(.35+s*.06, .005, .222), (.35+s*.055, -.06, .2), (.32+s*.03, -.1, .06), (.27, -.13-.02*k, .004), (.17, -.17+.02*k, .004), (.09, -.2-.01*k, .006), (.02, -.185, .07), (0, -.17, .118)], .0024, 'plastic'+c, 7, 6)
    blob(.008, (0, -.168, .12), 'cloth#1c1c1e', (1, 1, 1.4), sub=2)


@asset('buildings', 'mine-entrance-timber', WE+' survival-horror', 'tunnel gold rush cave')
def _():
    # one worn rock face with ledges, carved out for the tunnel
    P = [E((0, 1.6, .6), (3.6, 1.9, 3.1)), E((-2.2, 1.0, .3), (1.3, 1.3, 1.7), k=.35), E((2.3, .9, .4), (1.2, 1.2, 1.9), k=.35), E((.6, 1.9, 2.9), (1.7, 1.2, 1.0), k=.4), cut(B((0, 0, 1.1), (2.35, 3.6, 2.75), .5), .15), cut(B((0, 1, -2), (12, 12, 4), .01), .02)]
    def rel(V, N):
        lay = np.abs(((V[:, 2]+.2*ripple(V, .9, 3))*1.5) % 1-.5)*2
        out = (np.hypot(V[:, 0], (V[:, 2]-1.1)*.86) > 1.35) | (V[:, 1] < -.6)
        return (.1*lay**4+.13*ripple(V, 1.3, 9)-.05)*np.where(out, 1, .25)
    dark = lambda V: np.where((np.abs(V[:, 0]) < 1.25) & (V[:, 2] < 2.5) & (V[:, 1] > .3), np.clip(1.1-.55*V[:, 1], .12, 1), 1)
    rockc = lambda V, N, T: lin('#8a7660')*(np.clip(.8+.2*ripple(V, 1.3, 8), .55, 1.1)*np.clip(.85+.5*N[:, 2], .62, 1.12)*dark(V))[:, None]
    sculpt(P, .5, 72, 'stone#ffffff', relief=rel, tol=.35, soft=62, paint=rockc)
    with tone(.25, .08):
        for i in range(20):
            a, e = i*2.4 % math.pi, .15+1.2*((i*.618) % 1)
            x, z = 3.55*math.cos(a)*math.cos(e*.8), 3.35*math.sin(e)*(.75+.25*math.sin(a))
            y = 1.6-1.75*math.sin(a)*math.cos(e*.75)
            if abs(x) > 1.7 or z > 2.7:
                rock(rand(.8, 1.5), rand(.7, 1.1), rand(.6, 1.1), (x, y, max(0, z-.45)), 'stone#8a7660', (rand(-14, 14), rand(-14, 14), rand(0, 90)), sub=2, cuts=18)
    for i in range(18):
        a = math.pi*i/17
        x, y = (3.3+rand(-.3, .5))*math.cos(a), 1.2-(1.6+rand(0, .5))*abs(math.sin(a))**.3*(1 if abs(math.cos(a)) > .42 else 0)
        if abs(x) > 1.45:
            rock(rand(.25, .7), rand(.25, .6), rand(.2, .45), (x, y, 0), 'stone#7a6856', (0, 0, rand(0, 90)), sub=2)
    with tone(.25), grime(0, .6):
        for y in (-1.0, .2, 1.3):
            for s in sides():
                box(.27, .27, 2.4, (s*1.17, y, 0), 'wood#6a4a32', (0, s*-2, rand(-3, 3)), b=.03)
                beam((s*1.13, y, 1.85), (s*.7, y, 2.36), .13, .15, 'wood#6a4a32')
            tube([(-1.62, y, 2.5), (0, y, 2.53), (1.62, y, 2.5)], .155, 'bark#6a4a32', 14, 3)
        for i in range(8):
            box(rand(.3, .38), 2.75, .07, (-1.32+i*.377, .1+rand(-.1, .1), 2.63), 'driftwood', (0, 0, rand(-1.5, 1.5)), b=.008)
        [boards(1.5, 2.1, 7, .05, (s*1.36, .6, .05), 'driftwood', vert=True, rot=(0, 0, 90)) for s in sides()]
    for s in sides():
        [bolt((s*1.17, -1.15, z), .035, 'y') for z in (.4, 2.2)]; [box(.3, .3, .07, (s*1.17, -1.0, z), 'blackiron', (0, s*-2, 0)) for z in (.5, 1.75)]
    with at(0, -1.2, 2.28, (0, -3, 0)):
        boards(1.75, .5, 2, .05, m='wood#a08660', vert=True, nails=(-.78, .78)); sign('GOLD MINE', .2, (0, -.055, .15), 'paint#2a1c14', t=.012, serif=True)
    # track with flat-bottomed rail, plates and spikes, running into the dark
    [box(.09, 4.4, .02, (s*.36, -.6, .085), 'rust') for s in sides()]; [box(.022, 4.4, .07, (s*.36, -.6, .1), 'rust', b=.004) for s in sides()]; [box(.05, 4.4, .025, (s*.36, -.6, .165), 'steel#8a7a70', b=.008) for s in sides()]
    with tone(.4):
        for i in range(10):
            box(1.2, .19, .09, (rand(-.03, .03), -2.65+i*.46, 0), 'wood#5a4030', (0, 0, rand(-3, 3)), b=.015)
    [ball(.018, (s*.36+t*.055, -2.65+i*.46, .1), 'rust', seg=7, rows=4) for i in range(10) for s in sides() for t in sides()]
    for i in range(46):
        a, r = rand(-1.0, 1.0), rand(-2.8, -1.2)
        rock(rand(.05, .14), rand(.05, .12), rand(.03, .08), (a, r, 0), 'stone#8a7864', (0, 0, rand(0, 90)), sub=1)
    lamp(.36, (-.92, -1.1, 1.75), 'brass'); tube([(-1.1, -1.12, 2.2), (-.92, -1.12, 2.24), (-.92, -1.1, 2.1)], .014, 'blackiron', 6)
    barrel(.24, .62, (2.0, -1.2, 0)); boards(.62, .5, 4, .04, (-1.95, -1.25, .42), 'driftwood'); [boards(.62, .42, 3, .03, (-1.95, -1.25+s*.23, 0), 'driftwood', vert=True) for s in sides()]; [box(.03, .44, .42, (-1.95+s*.29, -1.25, 0), 'driftwood') for s in sides()]
    with at(1.62, -1.32, 0, (12, 14, 20)):
        tube([(0, 0, 0), (0, 0, .85)], [.022, .018], 'oak', 9, 0); tube([(-.3, 0, .72), (0, 0, .84), (.3, 0, .72)], [.006, .028, .006], 'iron', 8, 5)
    [blob(.03+.012*(i % 3), (-1.95+.16*math.cos(i*2.4), -1.25+.12*math.sin(i*2.4), .49), 'gold', n=.3, sub=1) for i in range(7)]


@asset('buildings', 'water-tank-railroad', WE, 'western tower wooden')
def _():
    d = 'walnut'
    for x in sides():
        for y in sides():
            beam((x*1.12, y*1.12, .12), (x*.86, y*.86, 3.1), .2, .2, d, (0, 1, 0)); box(.5, .5, .16, (x*1.13, y*1.13, 0), 'stone', b=.03); box(.24, .24, .12, (x*1.11, y*1.11, .2), 'iron')
        for z, r in ((1.05, 1.06), (2.1, .97)):
            beam((-r, x*r, z), (r, x*r, z), .1, .14, d); beam((x*r, -r, z+.02), (x*r, r, z+.02), .1, .14, d)
        for a, b in (((1.1, .25), (.99, 1.98)), ((.97, 2.15), (.88, 3.05))):
            for s in sides():
                rod((s*a[0], x*(a[0]+.03), a[1]), (-s*b[0], x*(b[0]+.03), b[1]), .016, 'iron'); rod((x*(a[0]+.03), s*a[0], a[1]), (x*(b[0]+.03), -s*b[0], b[1]), .016, 'iron')
            cyl(.09, .02, (0, x*((a[0]+b[0])/2+.03), (a[1]+b[1])/2), 'iron', axis='y'); cyl(.09, .02, (x*((a[0]+b[0])/2+.03), 0, (a[1]+b[1])/2), 'iron', axis='x')
    [box(.14, 2.7, .16, (-1.05+i*.42, 0, 3.0), d) for i in range(6)]; boards(2.75, 2.75, 11, .06, (0, 0, 3.17), 'driftwood', wob=.02)
    with tone(.45, .08):
        for i in range(36):
            a = i*TAU/36
            with at(1.2*math.cos(a), 1.2*math.sin(a), 3.23, (0, 0, math.degrees(a))):
                box(.06, .206, 2.08+.02*(i % 3), m='wood#8a6a48', b=.007)
    cyl(1.17, 1.9, (0, 0, 3.3), 'black', seg=36, b=0)
    for z in (3.4, 3.62, 3.9, 4.28, 4.72, 5.12):
        torus(1.237, .014, (0, 0, z), 'iron', seg=60, seg2=6)
        with at(1.24*math.cos(-.9+z*.7), 1.24*math.sin(-.9+z*.7), z, (0, 0, math.degrees(-.9+z*.7))):
            box(.05, .14, .05, m='iron', c=True); [bolt((0, s*.09, 0), .013, 'y', s=-s) for s in sides()]
    # shingled cone, finial, hatch
    lathe([(1.42, 0), (1.4, .03), (0, .84)], (0, 0, 5.28), 'wood#4a3524', 36)
    with tone(.5, .08):
        for r in range(7):
            R = 1.44-.2*r
            n = max(7, int(R*21))
            for i in range(n):
                with at(rot=(0, 0, (i+.5*(r % 2))*360/n)):
                    box(.27, R*TAU/n-.012, .022, (R-.115, 0, 5.335+.118*r), 'wood#6a4a30', (0, 31, 0), b=.003)
    lathe([(0, 0), (.13, 0), (.1, .1), (.04, .16), (.06, .22), (.02, .32), (0, .42)], (0, 0, 6.06), 'iron', 18)
    # swinging spout with counterweight chain, and a gauge
    cyl(.17, .1, (0, -1.27, 3.62), 'iron', axis='y'); [bolt((.13*math.cos(a), -1.33, 3.62+.13*math.sin(a)), .016, 'y') for a in np.arange(6)*TAU/6]
    with node('spout', 0, -1.42, 3.62):
        cyl(.13, .36, (0, 0, 0), 'iron', axis='x', seg=20); tube([(0, 0, 0), (0, -.35, -.08), (0, -.95, -.62), (0, -1.08, -1.0)], [.1, .115, .12, .135], 'metal#6a6e74', 16, 5); torus(.137, .014, (0, -1.08, -1.0), 'iron', rot=(-14, 0, 0), seg=20, seg2=6); torus(.128, .012, (0, -.5, -.2), 'iron', rot=(52, 0, 0), seg=20, seg2=6)
    beam((0, -1.15, 5.2), (0, -1.8, 5.2), .09, .1, d); cyl(.09, .05, (0, -1.74, 5.12), 'iron', axis='x'); chain((0, -1.8, 5.08), (0, -2.2, 3.25), .09, .012); chain((.25, -1.3, 5.1), (.25, -1.3, 4.3), .07, .01); cyl(.09, .2, (.25, -1.3, 4.1), 'blackiron')
    with at(-.62, -1.12, 3.5, (0, 0, -29)):
        box(.16, .03, 1.5, m='white'); [box(.1 if i % 2 else .14, .034, .012, (0, -.002, .1+i*.13), 'black', b=0) for i in range(11)]; box(.2, .05, .04, (0, -.02, .86), 'paint#c8302a')
    # ladder with hoops
    for s in sides():
        rod((1.42, s*.2, 0), (1.42, s*.2, 5.5), .024, 'iron'); [rod((1.2, s*.2, z), (1.42, s*.2, z), .014, 'iron', seg=6) for z in (3.4, 4.3, 5.1)]
    [rod((1.42, -.2, .3+i*.3), (1.42, .2, .3+i*.3), .015, 'iron', seg=6) for i in range(18)]
    [tuft(16, .3, .02, .2, at_=(x, y, 0)) for x, y in ((-1.3, -.9), (1.3, 1.2), (.4, -1.3), (-.5, 1.2))]


# ---- pirate cove
PI = 'open-world-adventure naval-combat action-roguelite'


@asset('fantasy', 'ship-wheel-helm', PI, 'pirate steering')
def _():
    mh, br = 'mahogany', 'brass'
    boards(.62, .5, 4, .04, (0, 0, 0), 'driftwood', nails=(-.26, .26)); box(.5, .4, .07, (0, 0, .04), 'walnut', b=.012); box(.4, .32, .05, (0, 0, .11), 'walnut', b=.012)
    lathe([(.145, 0), (.15, .04), (.11, .09), (.095, .16), (.1, .3), (.13, .42), (.1, .56), (.095, .66), (.125, .7), (.125, .74), (0, .75)], (0, 0, .16), mh, 28, sm=3); [torus(r, .009, (0, 0, z), br, seg=32, seg2=8) for r, z in ((.108, .26), (.104, .72))]; [bolt((x*.2, y*.15, .11), .013, 'z', br) for x in sides() for y in sides()]
    extr(spline([(-.12, 0), (.12, 0), (.13, .16), (.08, .27), (0, .3), (-.08, .27), (-.13, .16)], 4, True), .2, (0, 0, .91), mh, b=.02); cyl(.055, .36, (0, -.1, 1.07), br, axis='y'); [cyl(.075, .02, (0, y, 1.07), br, axis='y') for y in (.1, -.105)]; cyl(.16, .1, (0, .13, 1.07), 'oak', axis='y', seg=30)
    cord([(.165*math.cos(t), .095+.012*t/TAU, 1.07+.165*math.sin(t)) for t in np.linspace(-1.6, TAU*5-1.6, 90)], .0075, sm=0); [cord([(s*.165, .1+.03*s, 1.05), (s*.17, .1+.03*s, .6), (s*.14, .1+.03*s, .2)], .0075) for s in sides()]
    with node('wheel', 0, -.3, 1.07):
        with tone(.3):
            for i in range(8):
                a0, a1 = i*45+.4, i*45+44.6
                o = np.vstack([arc(.44, a0, a1, 9), arc(.355, a1, a0, 9)]); extr(o, .056, m=mh, b=.01)
                p = np.vstack([arc(.425, a0+20, a0+27, 4), arc(.37, a0+27, a0+20, 4)]); extr(p, .064, m='walnut', b=.003)
        for y in sides():
            for r in (.364, .431):
                torus(r, .0065, (0, y*.029, 0), br, axis='y', seg=64, seg2=8)
            for i in range(16):
                a = math.radians(i*22.5+11)
                ball(.007, (.398*math.cos(a), y*.0285, .398*math.sin(a)), br, s=(1, .5, 1), seg=9, rows=5)
        lathe([(0, -.075), (.05, -.075), (.075, -.06), (.105, -.05), (.112, -.03), (.112, .03), (.105, .05), (0, .05)], m=mh, seg=36, axis='y'); torus(.09, .007, (0, -.056, 0), br, axis='y', seg=36, seg2=8); lathe([(.058, 0), (.058, .016), (.045, .024), (.03, .034), (0, .038)], (0, -.066, 0), br, 28, (90, 0, 0)); extr(star(8, .036, .014), .008, (0, -.1, 0), br, b=.001)
        for i in ring(8, 0, 0, 'y'):
            lathe([(.016, .1), (.018, .125), (.026, .135), (.026, .145), (.017, .155), (.024, .2), (.026, .235), (.017, .29), (.024, .3), (.024, .31), (.016, .32), (.0165, .445), (.027, .45), (.027, .46), (.016, .475), (.0235, .53), (.024, .56), (.0175, .605), (.019, .625), (.013, .64), (0, .643)], m=mh if i else 'wood#9a4a30', seg=16)
            if i == 0:
                [torus(.019, .0045, (0, 0, .5+k*.009), 'rope', seg=16, seg2=6) for k in range(5)]


@asset('fantasy', 'treasure-map-compass', PI, 'pirate navigation x marks')
def _():
    W_, H_ = .6, .42
    def f(u, v, o=0.):
        x, y = (u-.5)*W_, (v-.5)*H_
        e = abs(2*u-1)
        return x, y*(1+.004*math.sin(u*37)+.006*math.sin(u*11)), .004+.012*max(0, e-.8)*5*max(0, e-.8)*5+.0022*math.sin(u*11)*math.sin(v*9)+.0014*abs(math.sin(u*math.pi*3))**6+o
    p = sheet(f, 60, 30, 'paper#e8cd95', .002); x, y = p.V[:, 0], p.V[:, 1]
    e = np.minimum(H_/2-np.abs(y), .06+0*x)/.06; shade(p, (np.clip(.45+.6*e+.12*ripple(p.V, 20, 4), .35, 1)*np.clip(1-.3*np.exp(-((x-.17)**2+(y+.1)**2)/.0016), 0, 1)*np.clip(1-.16*np.exp(-np.abs(np.abs(x)-.1)/.004), 0, 1))[:, None]*[1, .97, .9])
    for s in sides():
        sheet(lambda u, v: (s*(.3+(.0215-.004*u*2.2)*math.sin(u*TAU*2.2+math.pi)), (v-.5)*.43*(1+.01*math.sin(u*9)), .0235-(.0215-.004*u*2.2)*math.cos(u*TAU*2.2+math.pi)*-1), 50, 6, 'paper#d8b878', .0016)
        cyl(.0075, .47, (s*.3, 0, .0235), 'walnut', axis='y', seg=14); [lathe([(0, 0), (.012, 0), (.015, .006), (.011, .012), (.016, .02), (.008, .03), (0, .034)], (s*.3, t*.235, .0235), 'brass', 18, (-90*t, 0, 0)) for t in sides()]
    g = lambda x, y, o=.0016: f(x/W_+.5, y/H_+.5, o+.001)
    ink = 'paper#5a3a20'
    def line(P, r=.0011, m=ink, c=False, sm=4):
        tube([g(x, y) for x, y in spline(P, sm, c)], r, m, 5, 0, c, flat=.5)
    isl = spline([(-.2, -.06), (-.165, -.12), (-.1, -.125), (-.04, -.15), (.04, -.12), (.11, -.13), (.17, -.07), (.165, -.01), (.2, .04), (.14, .1), (.08, .105), (.03, .14), (-.05, .115), (-.12, .13), (-.175, .08), (-.16, .01)], 5, True)
    c0 = isl.mean(0)
    K = 7
    V = np.array([g(*(c0+(q-c0)*k/K), .0009) for k in range(K+1) for q in isl]); n = len(isl)
    F = [t for k in range(K) for i in range(n) for t in ((k*n+i, (k+1)*n+i, (k+1)*n+(i+1) % n), (k*n+i, (k+1)*n+(i+1) % n, k*n+(i+1) % n))][0:]
    emit(V, [t for t in F if len({tuple(np.round(V[j], 6)) for j in t}) == 3], 'paper#ffffff', tint=lin('#b9b478')*(.75+.25*np.repeat(np.arange(K+1)/K, n)[:, None][::-1][::-1]))
    line(isl[::2], .0014, c=True, sm=2); line([tuple(c0+(q-c0)*1.06) for q in isl[::3]], .0006, c=True, sm=2)
    for i in range(15):
        t = i/14
        x, y = -.15+.27*t, -.07+.11*math.sin(t*5)*t+.05*t
        with at(*g(x, y), rot=(0, 0, math.degrees(math.atan2(.55*math.cos(t*5)*t+.11*math.sin(t*5)+.05, .27)))):
            box(.011, .0035, .0012, m='paint#a82a1a', b=0)
    for a in (45, -45):
        with at(*g(.145, .058, .0022), rot=(0, 0, a)):
            box(.046, .008, .0016+.0006*(a > 0), m='paint#a82a1a', b=.0004)
    for i, (x, y, k) in enumerate(((-.06, .06, 1), (-.03, .072, 1.3), (.005, .062, .9))):
        line([(x-.018*k, y), (x-.002, y+.03*k), (x+.018*k, y)], .001, sm=1); [line([(x+.004*j*k, y+.024*k-.006*j*k), (x+.004*j*k+.004, y+.004)], .0005, sm=1) for j in range(3)]
    for x, y in ((-.12, -.02), (-.1, -.045), (-.135, -.05), (.06, -.07), (.085, -.085)):
        line([(x, y), (x, y+.012)], .0008, sm=1); line([(x+.008*math.cos(a), y+.016+.007*math.sin(a)) for a in np.arange(7)*TAU/7], .0008, c=True, sm=2)
    [line([(x+i*.012, y+.003*(i % 2)) for i in range(5)], .0007) for x, y in ((.2, -.08), (.21, -.1), (-.24, .02), (-.245, .04), (.05, .17), (-.15, -.17))]
    with at(*g(.215, .14, .001)):
        for i in range(8):
            r = .032 if i % 2 == 0 else .018
            with at(rot=(0, 0, i*45)):
                extr([(-.004, .0), (0, r), (0, 0)], .0012, m='paint#7a2a1a', plane='xy', b=0); extr([(0, 0), (0, r), (.004, 0)], .0008, m=ink, plane='xy', b=0)
    # brass pocket compass
    with at(-.2, .12, .0085, (0, 0, -20)):
        lathe([(0, 0), (.036, 0), (.044, .004), (.046, .009), (.045, .017), (.047, .018), (.047, .021), (.041, .021), (.041, .012), (0, .012)], m='brass', seg=40); [torus(.0468, .0009, (0, 0, z), 'brass', seg=44, seg2=6) for z in (.006, .0135)]
        cyl(.0405, .0008, (0, 0, .0118), 'paper#f4ead0', seg=36); extr(star(4, .03, .0055), .0006, (0, 0, .0126), 'paper#3a4a6a', 'xy', b=0); extr(star(4, .019, .005, 45), .0005, (0, 0, .0126), 'paper#a83a2a', 'xy', b=0)
        for i in range(36):
            with at(rot=(0, 0, i*10)):
                box(.0006, .0042 if i % 3 else .007, .0004, (0, .0365, .0126), 'black', b=0)
        with at(0, 0, .0155, (0, 0, 28)):
            [extr([(-.0032, 0), (.0032, 0), (0, .033*s)][::s], .0009, m=m, plane='xy', b=0) for s, m in ((1, 'gloss#c8202a'), (-1, 'darksteel'))]; lathe([(0, 0), (.0035, 0), (.002, .0025), (0, .003)], m='brass', seg=14)
        lathe([(0, 0), (.0405, 0), (.03, .0016), (0, .0024)], (0, 0, .0188), 'glass', 30)
        cyl(.004, .018, (0, .048, .02), 'brass', axis='x', seg=14)
        with at(0, .049, .022, (68, 0, 0)):
            lathe([(0, 0), (.04, 0), (.046, .002), (.047, .006), (.043, .009), (.036, .0105), (0, .012)], (0, .046, -.004), 'brass', 40); extr(star(8, .026, .012), .001, (0, .046, .0075), 'gold', 'xy', b=.0002)
        torus(.009, .0016, (0, -.055, .012), 'brass', seg=18, seg2=7); cyl(.004, .008, (0, -.047, .012), 'brass', axis='y', seg=12)
    [coin_(x, y, a) for x, y, a in ((.235, -.165, 0), (.268, -.14, 24), (.21, -.182, 6), (.25, -.19, -14))]


def coin_(x, y, a):
    with at(x, y, .0105+abs(a)*.0003, (a*.5, a*.3, a*7)):
        lathe([(0, 0), (.0175, 0), (.0185, .0006), (.0185, .0024), (.0175, .003), (.0155, .003), (.015, .0022), (0, .0022)], m='gold', seg=30); extr(star(4, .009, .004), .0008, (0, 0, .0021), 'gold', 'xy', b=.0002); [ball(.0009, (.0128*math.cos(q), .0128*math.sin(q), .0022), 'gold', seg=6, rows=4) for q in np.arange(16)*TAU/16]


def coin_(x, y, a):
    cyl(.018, .004, (x, y, .012+a*.0002), 'gold', seg=18, rot=(a*.4, 0, 0))


@asset('characters', 'pirate-captain', PI+' '+RPG, 'human hat hook parrot')
def _():
    sk, ct, tr = '#c98f68', '#7a1f24', 'gold'
    (wr, dr), (wl, dl) = figure(sk, '#7a1f24', '#3a3230', front=('#e4dac4', .1), arms=(((-.33, .05, 1.2), (-.3, -.17, 1.06)), ((.33, .04, 1.19), (.29, -.18, 1.12))), legs=(((-.12, -.05, .52), (-.15, .0, .1)), ((.12, -.01, .52), (.15, .06, .1))), fold=1.2)
    head((0, -.02, 1.675), .235, sk, '#4a6a5a', '#1c1410', (2, 0, 6), age=1, nose=1.25, jaw=1.1)
    cap_hair((0, -.02, 1.675), .235, 'hair#1c1410', 'long', 26, .2, (2, 0, 6), puff=1.03)
    # full beard in locks with two bead-tied braids
    with at(0, -.02, 1.675, (2, 0, 6)):
        for i in range(38):
            a = -1.35+2.7*((i*.618) % 1)
            z = -.045-.045*((i*.38) % 1)*(1-.3*abs(a))
            p = np.array((.066*math.sin(a), .0-.082*math.cos(a), z))
            l = .075+.05*math.cos(a)
            t = tube([p, p+[.012*math.sin(a), -.014*math.cos(a), -l*.45], p+[.004*math.sin(a*5), -.002, -l]], [.009, .0105, .001], 'hair#1c1410', 5, 2, flat=.6); shade(t, rand(.7, 1))
        for s in sides():
            tube([(0, -.107, -.036), (s*.022, -.101, -.04), (s*.05, -.082, -.052), (s*.07, -.075, -.042)], [.0075, .008, .006, .001], 'hair#1c1410', 7, 4)
            for k in range(6):
                ball(.0085-.0006*k, (s*(.02+.003*k), -.085+.004*k, -.15-.0125*k), 'hair#1c1410', s=(1, .9, 1.1), rot=(0, 25*(-1)**k, 0), seg=8, rows=6)
            cyl(.0085, .009, (s*.038, -.062, -.232), 'gold', seg=12)
        # eyepatch with strap
        ball(.021, (-.031, -.078, .007), 'leather~.3#17120f', s=(1.05, .55, 1), seg=20, rows=12); tube([(-.075, -.02, .028), (-.045, -.078, .022), (-.015, -.1, .034), (.03, -.088, .055), (.074, -.02, .07), (.05, .08, .07), (-.05, .085, .04)], .0025, 'leather~.3#17120f', 6, 4, True, flat=2)
    # greatcoat open at the front, flared skirts with folds, gold braid
    def skirt(u, v, o=0.):
        a = math.radians(24+312*u)
        fl = .175+.15*v**1.2+.022*math.sin(u*TAU*7+.6)*v
        return (fl+o)*math.sin(a), .01-(fl*.86+o)*math.cos(a)+.03*v, 1.06-.62*v+.015*math.sin(u*TAU*3)*v
    p = sheet(skirt, 44, 8, 'cloth'+ct, .012); shade(p, np.clip(.8+.35*np.sin(np.arctan2(p.V[:, 0], -p.V[:, 1])*7+2)*np.clip((1.06-p.V[:, 2])/.6, 0, 1), .55, 1)[:, None])
    tube([skirt(u, 1) for u in np.linspace(0, 1, 60)], .007, tr, 6, 0)
    for e, s in ((0., -1), (1., 1)):
        tube([skirt(e, v, .004) for v in np.linspace(0, 1, 12)], .007, tr, 6, 0)
    def jacket(u, v):
        a = math.radians(26+308*u)
        z = 1.06+.41*v
        r = np.interp(v, [0, .3, .7, 1], [.172, .166, .187, .16])
        d = np.interp(v, [0, .3, .7, 1], [.132, .124, .132, .098])
        return r*math.sin(a), .008-d*math.cos(a), z+.012*math.cos(a)*v
    sheet(jacket, 36, 7, 'cloth'+ct, .014)
    for s in sides():
        e = 0 if s > 0 else 1
        tube([jacket(e, v) for v in np.linspace(0, 1, 9)], .0075, tr, 6, 0)
        sheet(lambda u, v, s=s: (s*(.055+.04*u*(1-.35*v)+.028*v), -.118-.012*math.sin(u*math.pi)+.03*v, 1.2+.29*v), 5, 8, 'cloth#8f2a2e', .008)
        [(ball(.0085, (s*.125, -.112-.01*(i == 1), 1.13+i*.075), tr, s=(1, .6, 1), seg=12, rows=8), rod((s*.125, -.112-.01*(i == 1), 1.13+i*.075), (s*.09, -.128, 1.13+i*.075), .0025, tr, seg=6)) for i in range(4)]
        # epaulettes and turned-back cuffs
        extr(circ(.052, 24, ry=.042), .012, (s*.19, .015, 1.505), tr, 'xy', b=.004, rot=(0, s*22, 0)); [tube([(s*.19+.05*math.cos(a)+s*.004, .015+.042*math.sin(a), 1.505-s*0-.012*(s*math.cos(a) > 0)), (s*.19+.056*math.cos(a)+s*.01, .015+.047*math.sin(a), 1.46-.02*(s*math.cos(a) > 0))], .0035, tr, 5, 0) for a in np.arange(18)*TAU/18]
        w, d = ((wl, dl) if s > 0 else (wr, dr)); M = frame(w-d*.13, d, (0, 0, 1)); S.stack.append(S.stack[-1] @ M)
        lathe([(.047, 0), (.064, .006), (.07, .09), (.064, .094), (.05, .05)], m='cloth#8f2a2e', seg=26, axis='x'); torus(.069, .0045, (.09, 0, 0), tr, axis='x', seg=26, seg2=6); [ball(.007, (.03+i*.022, .066*q, 0), tr, seg=9, rows=6) for i in range(3) for q in sides()]
        S.stack.pop()
        with at(*(w-d*.035)):
            M = frame((0, 0, 0), d, (0, 0, 1)); S.stack.append(S.stack[-1] @ M); [torus(.036+.006*k, .008, (.02-.012*k, 0, 0), 'cloth#f0ead8', axis='x', seg=20, seg2=7) for k in range(3)]; S.stack.pop()
    # ruffled jabot, waistcoat, sash, belt and baldric
    [sheet(lambda u, v, i=i: ((u-.5)*(.045+.012*i)*(.35+.75*v), -.112-.012*i-.009*math.sin(u*TAU*2.5+i)*v-.014*v, 1.5-.036*i-.06*v+.006*math.cos(u*TAU*2.5+i)*v), 18, 3, 'cloth~.4#f0ead8', .003) for i in range(4)]
    for i in range(3):
        z = 1.0+i*.024
        tube([(.166*math.sin(a), .008-.128*math.cos(a), z+.006*math.sin(a*3+i)) for a in np.arange(26)*TAU/26], .017, 'cloth#c89a3a', 8, 0, True, flat=1.1)
    [sheet(lambda u, v, k=k: (-.13+.02*k-.04*v+(u-.5)*.055, -.13-.04*v-.01*math.sin(u*6), 1.0-.3*v+.03*k), 8, 8, 'cloth#c89a3a', .006) for k in range(2)]
    tube([(-.165, .0, 1.05), (-.1, -.118, 1.17), (.05, -.142, 1.33), (.15, -.06, 1.46), (.12, .1, 1.42), (-.05, .14, 1.2)], .02, 'leather~.5#3a2418', 8, 5, flat=.28); box(.055, .012, .05, (-.03, -.142, 1.235), 'gold', (0, -45, 0), b=.004)
    boot((-.15, .0, 0), .4, '#2a201c', -12, .064, cuff='#3a2c26'); boot((.15, .06, 0), .4, '#2a201c', 14, .064, cuff='#3a2c26')
    # cutlass in the right hand, hook for the left
    hand(wr, dr, (-.9, .1, .3), 1.02, sk, side=-1, grip=True, spread=2)
    n = np.array((-.9, .1, .3)); n -= dr*(n @ dr); n /= np.linalg.norm(n)
    ax = np.cross(dr, n); c0 = wr+dr*.068-n*.03
    if ax[2] < 0:
        ax = -ax
    M = frame(c0, ax, dr); S.stack.append(S.stack[-1] @ M)
    lathe([(0, -.075), (.012, -.075), (.014, -.06), (.011, 0), (.013, .05), (0, .05)], m='leather~.4#2a1a12', seg=16, axis='x'); ball(.017, (-.082, 0, 0), 'gold', seg=16, rows=11); extr(circ(.045, 28, ry=.034), .005, (.054, 0, 0), 'gold', 'yz', b=.0015); [tube([(.052, y, .035), (.0, y*1.4, .062), (-.075, y*.5, .02)], .0035, 'gold', 7, 5) for y in (-.012, .0, .012)]
    B_ = lambda x, k: (x, 0, -.0+.13*((x-.056)/.62)**2+k)
    loft([[(x, 0, B_(x, 0)[2]+h0), (x, .0022*q, B_(x, 0)[2]+.4*h1), (x, .0022*q, B_(x, 0)[2]-.0+h0*.4), (x, 0, B_(x, 0)[2]+h1), (x, -.0022*q, B_(x, 0)[2]+h0*.4), (x, -.0022*q, B_(x, 0)[2]+.4*h1)][0:1]+[(x, .0026*q, B_(x, 0)[2]), (x, 0, B_(x, 0)[2]+h1), (x, -.0026*q, B_(x, 0)[2])] for x, h0, h1, q in ((.056, .017, -.017, 1), (.25, .018, -.018, 1), (.42, .021, -.022, 1), (.54, .02, -.02, .9), (.62, .012, -.008, .6), (.675, .0, -.0005, .1))], 'steel', soft=22)
    S.stack.pop()
    M = frame(wl, dl, (0, 0, 1)); S.stack.append(S.stack[-1] @ M)
    lathe([(0, .055), (.03, .052), (.038, .035), (.041, -.02), (0, -.02)], m='leather~.4#2a1a12', seg=24, axis='x'); [torus(r, .0035, (x, 0, 0), 'gold', axis='x', seg=24, seg2=7) for r, x in ((.0385, .03), (.041, -.005))]; tube([(.045, 0, 0), (.1, 0, 0), (.125, 0, .012), (.15, 0, .045), (.13, 0, .08), (.095, 0, .075), (.085, 0, .052)], [.0085, .0085, .008, .0075, .006, .004, .0008], 'steel', 11, 5); S.stack.pop()
    # tricorn with braid, badge and plume
    with at(0, -.018, 1.748, (-5, 3, 6)):
        lathe([(.088, 0), (.09, .03), (.08, .07), (.05, .088), (0, .09)], m='cloth~.5#1c1a1e', seg=36, sm=3)
        def br(u, v, o=0.):
            a = u*TAU
            q = .5+.5*math.cos(3*a+math.pi)  # 1 at the turned-up sides
            r = .09+v*(.105-.06*q)
            return (r+o)*math.sin(a)*(1+.05*v), -(r*1.08+o)*math.cos(a), .004+.105*v*q**.8+.012*v*(1-q)
        sheet(br, 46, 4, 'cloth~.5#1c1a1e', .007); tube([br(u, 1) for u in np.arange(54)/54], .0055, tr, 6, 0, True); torus(.0905, .006, (0, 0, .012), 'leather~.4#4a2a1a', seg=40, seg2=7)
        with at(0, -.112, .05, (-14, 0, 0)):
            sculpt([E((0, 0, .012), (.016, .012, .015), '#ece4d0'), E((0, -.002, -.004), (.0095, .009, .008), '#ece4d0', .004)]+mir(cut(E((.0062, -.011, .011), (.0044, .006, .0048)), .001))+[cut(E((0, -.012, .003), (.0018, .004, .0028)), .001)], .004, 40, 'leaf#ffffff'); [(rod((-s*.03, .0, -.022), (s*.03, 0, .004), .0032, 'leaf#ded3b8', seg=8), [ball(.0048, (q*s*.031, t*.0015, (-.022 if q < 0 else .004)), 'leaf#ded3b8', seg=8, rows=6) for q in sides() for t in sides()]) for s in sides()]
        for k in range(3):
            q = spline([(.07, .06, .06), (.12+.01*k, .1, .13+.02*k), (.12+.03*k, .19, .16+.03*k), (.09+.04*k, .27+.02*k, .09+.04*k)], 6)
            for i in range(0, len(q)-1):
                d = q[i+1]-q[i]; d /= np.linalg.norm(d)
                for s in sides():
                    n = np.cross(d, (0, 0, 1)); l = .055*math.sin(math.pi*min(1, .2+.75*i/len(q)))
                    feather(l*1.1, .03, M=frame(q[i], d*.9+n*s*.55-np.array((0, 0, .15)), (0, 0, 1)), c=('#efe6d4', '#ffffff'), m='leaf#ffffff', n=3, seed=i)
            tube(q, [.0025, .001], 'leaf#e8e0d0', 6, 0)
    # macaw on the left shoulder
    with at(.215, .02, 1.515, (0, 0, -14)):
        R_, Y_, B_2 = '#d0281e', '#f0c030', '#2f62c0'
        s_ = sculpt([L([(0, .035, .02), (0, .0, .075), (0, -.012, .125)], [.026, .04, .03], R_), E((0, -.022, .158), (.028, .033, .029), R_, .015), E((0, -.043, .152), (.02, .013, .016), '#f4ece0', .006)], .02, 46, 'fur~.3#ffffff')
        hairs(s_, 110, .016, .012, lambda P: np.tile([0, .5, -1.], (len(P), 1)), .14, 'leaf#ffffff')
        tube([(0, -.05, .166), (0, -.069, .163), (0, -.077, .15), (0, -.072, .138)], [.012, .0115, .007, .0008], 'gloss#ece2cc', 12); tube([(0, -.047, .145), (0, -.06, .14), (0, -.064, .145)], [.008, .006, .001], 'gloss#1c1a1a', 9); eyes(.0225, -.039, .167, .0042, white='gloss#f4f0d8')
        for s in sides():
            for r, (l, c) in enumerate(((.055, (R_, '#e8481e')), (.08, (Y_, '#f4d860')), (.12, (B_2, '#4a86e0')))):
                [feather(l, .02, M=frame((s*(.036-.002*r), -.012+.012*i, .108-.014*r-.004*i), (-s*.1, .42, -1), (s, .1, 0)), c=c, seed=i+r*9, n=4, notch=.05) for i in range(5)]
            [tube([(s*.014, .0, .02), (s*.014+q*.008, -.02, .004), (s*.014+q*.011, -.028, -.008)], [.005, .0045, .002], 'gloss#4a4440', 6) for q in (-1, 0, 1)]
        [feather(.17-.02*abs(i), .017, M=frame((i*.005, .045, .015), (i*.05, .4, -1), (0, 1, .4)), c=(R_, B_2 if i % 2 else R_), seed=i, n=5) for i in range(-2, 3)]


@asset('nature', 'pirate-skull-island', PI, 'rock cave tropical landmark')
def _():
    c = '#9a907e'
    P = [E((0, .3, .1), (3.1, 2.7, .75), c), E((0, .25, 2.75), (1.75, 1.95, 1.65), c, .7), E((0, -.55, 1.5), (1.25, 1.25, .95), c, .5), E((0, -.75, .85), (1.0, 1.05, .6), c, .3)]
    P += mir(C((.25, -1.62, 3.0), (1.25, -1.25, 2.95), .22, .2, c, .25), E((1.12, -1.05, 1.95), (.42, .5, .3), c, .3), cut(E((.68, -1.75, 2.42), (.5, .85, .46), rot=(0, 12, 0)), .1), cut(E((1.75, -.3, 2.5), (.5, .8, .6)), .4))
    P += [C((0, -1.62, 2.55), (0, -1.72, 2.15), .16, .2, c, .15)]+mir(cut(E((.13, -1.85, 1.85), (.12, .5, .26), rot=(0, 12, 0)), .06))+[cut(E((0, -1.7, .75), (.78, 1.5, .44)), .1)]
    for i in range(7):
        x = -.6+.2*i
        P += [B((x, -1.5+.35*x*x-.1*(i % 2), 1.2), (.17, .24, .34+.05*(i % 3)), .06, '#c4b89e', .04)]
        if i not in (0, 3, 6):
            P += [B((x, -1.46+.35*x*x, .36), (.18, .24, .3), .06, '#c4b89e', .04)]
    P += [cut(L([(.5, -1.45, 3.9), (.75, -1.1, 3.75), (.72, -.9, 4.1), (1.1, -.55, 3.8)], .05), .05), cut(B((0, 0, -1), (12, 12, 2), .01), .02)]
    rel = lambda V, N: (.05*np.abs(((V[:, 2]+.25*ripple(V, .8, 3))*2.2) % 1-.5)*2-.03+.045*ripple(V, 2.6, 5)+.02*ripple(V, 7, 6))*np.where(V[:, 2] > .15, 1, .3)
    def paint(V, N, T):
        k = np.clip((N[:, 2]-.55)*2.5+.5*ripple(V, 2, 4), 0, 1)*np.clip((V[:, 2]-3.2)*1.5, 0, 1)
        drip = np.clip(ripple(V, 1.6, 12, (1, 1, .12)), 0, 1)*.35
        w = np.clip(1-(V[:, 2]-.05)/.35, 0, 1)
        T = T*(np.clip(.85+.2*ripple(V, 1.4, 7), .6, 1.1)-drip)[:, None]
        T = T*(1-k[:, None])+lin('#5f7a38')*k[:, None]
        return T*(1-.55*w[:, None])+lin('#3a4a34')*.55*w[:, None]
    sculpt(P, .4, 104, 'stone#ffffff', relief=rel, paint=paint, tol=.3)
    # shelving beach, shallows and foam
    ang = lambda a: 1+.07*math.sin(3*a+1)+.05*math.sin(5*a)
    def beach(u, v):
        a = u*TAU
        r = 4.0*ang(a)*v
        return r*math.cos(a), -.15+r*.92*math.sin(a), .2-.34*v**2.2+.02*math.sin(a*9+v*8)*v
    sheet(beach, 90, 12, 'sand', 0)
    p = sheet(lambda u, v: ((4.9+.0)*ang(u*TAU)*(.7+.3*v)*math.cos(u*TAU), -.15+4.55*ang(u*TAU)*(.7+.3*v)*math.sin(u*TAU), (.0+.05*math.sin(v*16+1.2*math.sin(u*TAU*3)+.7*math.sin(u*TAU*7+v*4))*min(1, (1-v)*5)+.012*math.sin(u*TAU*20+v*9))), 130, 16, 'gloss#ffffff', 0); r = np.hypot(p.V[:, 0]/4.9, (p.V[:, 1]+.15)/4.55); k = np.clip((r-.72)/.25, 0, 1)[:, None]; cs = lin('#7ad8cc')*(1-k)+lin('#14688f')*k; qa = np.arctan2(p.V[:, 1]+.15, p.V[:, 0]); fo = np.clip(1-np.abs(fbm(np.c_[p.V[:, :2], 0*r], 1.1, 6, 3))*7, 0, 1)*np.clip(1.5-1.1*r, 0, 1)+np.clip(1-np.abs(r-.845-.012*np.sin(qa*9)-.01*np.sin(qa*23))/.028, 0, 1); shade(p, np.clip(cs+(lin('#f6fdfd')-cs)*np.clip(fo, 0, 1)[:, None]**1.4, 0, 1))
    for q, w in ((.985, .035),):
        tube([(3.95*q*ang(a)*math.cos(a), -.15+3.95*q*.92*ang(a)*math.sin(a), .035+.01*math.sin(a*13)) for a in np.arange(80)*TAU/80], [w*(.6+.4*abs(math.sin(i*1.7))) for i in range(80)], 'snow', 6, 0, True, flat=.35)
    for s in sides():
        flame(.5, .14, (s*.68, -1.35, 2.08)); rock(.5, .4, .12, (s*.68, -1.3, 2.0), 'stone#5a5248', sub=2)
    for k, (x, y, h, l) in enumerate(((2.75, -.75, 2.7, .55), (-2.8, .0, 2.2, -.5), (3.1, .6, 2.0, .7), (-2.4, -1.75, 1.6, -.35))):
        q = spline([(x, y, .0), (x+l*.25, y-.05, h*.35), (x+l*.7, y-.05, h*.7), (x+l*1.4, y-.15, h)], 6)
        lathe_r = np.linspace(.13, .07, len(q)); tube(q, [r*(1+.12*(i % 2)) for i, r in enumerate(lathe_r)], 'bark#9a7a56', 10, 0)
        t = np.array(q[-1]); [ball(.07, tuple(t+[.1*math.cos(a), .1*math.sin(a), -.07]), 'bark#5a3a22', seg=10, rows=7) for a in (0, 2.1, 4.2)]
        for i in range(9):
            a = i*TAU/9+k; d = np.array([math.cos(a), math.sin(a), 0]); j = rand(.8, 1.1)
            plume([t, t+d*.42*j+[0, 0, .26], t+d*.85*j+[0, 0, .12], t+d*1.12*j+[0, 0, -.32]], .34, 13, r=(.016, .004), tint=('#2f6a2e', '#8fbf4a'), w=.035)
    [rock(rand(.25, .6), rand(.25, .5), rand(.15, .35), (3.3*math.cos(a), -.1+3.0*math.sin(a), -.02), 'stone#7a7264', sub=2) for a in (.1, .7, 1.5, 2.2, 2.9, 3.7, 4.2, 5.3, 5.9)]
    [tuft(16, .35, .03, .15, at_=(1.1*math.cos(i*1.05), .3+1.1*math.sin(i*1.05), 4.08)) for i in range(6)]; [tuft(14, .35, .03, .2, at_=(x, y, .1)) for x, y in ((2.4, -1.3), (-2.2, -1.3), (2.9, .2), (-3.0, .5))]
    boards(.5, .3, 2, .05, (1.35, -2.7, .08), 'driftwood', rot=(0, 0, 25)); box(.4, .26, .22, (1.35, -2.7, .1), 'walnut', (0, 0, 25))


@asset('fantasy', 'rum-bottles-crate', PI, 'pirate tavern drink')
def _():
    d = 'driftwood'
    for s in sides():
        boards(.52, .19, 2, .016, (0, s*.172+(.008 if s < 0 else -.008), .022), d, vert=True, gap=.018, nails=(-.235, .235), wob=.006) if s < 0 else boards(.52, .19, 2, .016, (0, .172, .022), d, vert=True, gap=.018, nails=(-.235, .235), rot=(0, 0, 180))
        with tone(.3):
            [box(.016, .328, .078, (s*.245, 0, .03+i*.094), d, b=.003) for i in range(2)]; [box(.036, .036, .225, (s*.218, t*.143, .004), 'wood#7a6a58', b=.004) for t in sides()]
        cord([(s*.253, -.06, .18), (s*.285, -.045, .17), (s*.295, 0, .15), (s*.285, .045, .17), (s*.253, .06, .18)], .006)
    boards(.5, .32, 4, .012, (0, 0, .01), d); sign('RUM', .07, (-.02, -.1905, .055), 'paint#3a1c12', t=.002, serif=True)
    # straw packing
    for i in range(90):
        a, r = i*2.4, math.sqrt(i/90)
        x, y, b = .2*r*math.cos(a), .125*r*math.sin(a), rand(0, TAU)
        tube([(x, y, .028+rand(0, .02)), (x+.025*math.cos(b), y+.025*math.sin(b), .05+rand(0, .02)), (x+.05*math.cos(b), y+.05*math.sin(b), .035+rand(0, .03))], [.0012, .0014, .0006], 'straw', 4, 2) if abs(x+.05*math.cos(b)) < .22 and abs(y+.05*math.sin(b)) < .14 else None
    PR = [(0, .01), (.02, .002), (.045, 0), (.051, .004), (.0525, .02), (.0525, .135), (.0505, .158), (.04, .183), (.024, .205), (.0178, .225), (.0158, .285), (.0195, .287), (.0205, .295), (.0195, .303), (.0165, .305)]
    def rum(c, full, lab, wax=None):
        lathe(PR+[(.0125, .304), (0, .29)], m='gem'+c, seg=30)
        if lab:
            lathe([(.0531, 0), (.0533, .001), (.0533, .069), (.0531, .07)], (0, 0, .055), 'leaf#e4d2a4', 40)
            [torus(.0533, .0007, (0, 0, .055+z), 'leaf#a88a4a', seg=40, seg2=5) for z in (.004, .066)]
            with at(0, -.0536, .055):
                sign('XXX', .02, (0, 0, .036), 'paint#7a2018', t=.0012, serif=True); box(.045, .0012, .002, (0, 0, .03), 'black', b=0); box(.034, .0012, .002, (0, 0, .02), 'black', b=0); box(.045, .0012, .002, (0, 0, .062), 'black', b=0)
        if wax:
            lathe([(.017, -.045), (.0185, -.03), (.0215, -.012), (.022, .0), (.0205, .012), (.012, .018), (0, .019)], (0, 0, .305), 'wax'+wax, 22); [tube([(.0185*math.cos(a), .0185*math.sin(a), .272), (.0178*math.cos(a), .0178*math.sin(a), .272-rand(.01, .03))], [.0035, .002], 'wax'+wax, 6, 0) for a in (.4, 1.7, 2.9, 4.4, 5.4)]
        else:
            lathe([(0, -.012), (.0118, -.012), (.0125, .0), (.0135, .014), (.0125, .019), (0, .02)], (0, 0, .306), 'wood~.3#c89a68', 16)
    for i in range(3):
        for j in range(2):
            if (i, j) != (2, 0):
                with at((i-1)*.142, (j-.5)*.142, .028, (rand(-2, 2), rand(-2, 2), rand(-25, 25))):
                    rum('#5a3a1a' if (i+j) % 2 else '#1f4a2c', .6, (i+j) % 2 == 0 or j == 0, '#8a1f1c' if i == j else None)
    with at(.12, -.33, .053, (90, 0, 70)):
        with at(0, 0, 0, (0, 0, 150)):
            rum('#5a3a1a', .4, True)
    # wooden tankard with foam
    with at(.4, .05, 0):
        with tone(.3):
            for i in range(12):
                a0, a1 = i*TAU/12+.01, (i+1)*TAU/12-.01
                loft([[(r*k*math.cos(a), r*k*math.sin(a), z) for a, k in ((a0, .88), (a1, .88), (a1, 1), ((a0+a1)/2, 1.012), (a0, 1))] for r, z in ((.045, 0), (.049, .05), (.052, .118))], 'oak', soft=20)
        cyl(.043, .01, m='oak'); [lathe([(r, 0), (r+.0035, 0), (r+.0035, .012), (r, .012)], (0, 0, z), 'iron', 28) for r, z in ((.0458, .012), (.0505, .088))]; tube([(.048, 0, .1), (.085, 0, .098), (.096, 0, .07), (.085, 0, .035), (.047, 0, .024)], [.008, .009, .0095, .009, .008], 'oak', 10, 4, flat=1.3)
        cyl(.045, .01, (0, 0, .098), 'food#e8d8b0', seg=24); [blob(rand(.01, .017), (.03*math.sqrt(i/16)*math.cos(i*2.4), .03*math.sqrt(i/16)*math.sin(i*2.4), .112), 'food#f8f0dc', n=.1, sub=2) for i in range(16)]


@asset('fantasy', 'telescope-spyglass-brass', PI, 'pirate navigation')
def _():
    b, l = 'brass', 'leather~.35#5a2a1a'
    with at(0, 0, .0385, (0, 0, 20)):
        lathe([(.0338, -.215), (.034, -.213), (.034, -.022), (.0338, -.02)], m=l, seg=44, axis='y'); [tube([(.0343*math.cos(a), y, .0343*math.sin(a)) for y in np.linspace(-.205, -.03, 2)], .0006, 'cloth#d8b878', 4, 0) for a in (-1.62, -1.52)]; [box(.004, .003, .0008, (.0345*math.cos(-1.57), -.2+i*.0085, .0345*math.sin(-1.57)), 'cloth#d8b878', b=0) for i in range(21)]
        # tubes with knurled rings, engraved bands and a sliding lens cap
        lathe([(.0265, -.03), (.0268, -.028), (.0268, .118), (.0265, .12)], m=b, seg=40, axis='y'); lathe([(.0205, .11), (.0208, .112), (.0208, .238), (.0205, .24)], m=b, seg=36, axis='y')
        for y, r, w in ((-.215, .0375, .018), (-.022, .037, .014), (.118, .0298, .012), (.232, .0245, .012)):
            lathe([(r*.86, -w*.7), (r*.97, -w*.6), (r, -w*.45), (r, w*.45), (r*.97, w*.6), (r*.8, w*.75)], (0, y, 0), b, 72, axis='y', flute=(36, .012)); [torus(r*1.0, .0011, (0, y+t*w*.52, 0), b, axis='y', seg=44, seg2=6) for t in sides()]
        [torus(.0269, .0009, (0, y, 0), b, axis='y', seg=40, seg2=6) for y in (.03, .036, .075, .081)]; [torus(.0209, .0008, (0, y, 0), b, axis='y', seg=36, seg2=6) for y in (.16, .165, .2)]
        for i in range(6):
            tube([(.0269*math.sin(a), .0555+.012*math.sin(a*6+q), .0269*math.cos(a)) for a in np.linspace(i*TAU/6, (i+1)*TAU/6, 9) for q in (0,)], .0007, 'gold', 4, 0)
        lathe([(.0365, -.262), (.0385, -.258), (.0385, -.226), (.0365, -.222), (.0335, -.222), (.0335, -.245), (.0325, -.262)], m=b, seg=44, axis='y'); lathe([(0, -.252), (.02, -.2505), (.0333, -.246), (.0333, -.24), (0, -.24)], m='gem#a8c4d8', seg=36, axis='y')
        lathe([(.0205, .238), (.024, .242), (.0275, .254), (.0285, .266), (.0275, .272), (.018, .27), (.011, .262), (.0105, .258), (0, .258)], m='ebony', seg=36, axis='y'); lathe([(0, .261), (.0105, .26), (.0105, .257), (0, .257)], m='gem#7a98b0', seg=20, axis='y')
        for y in (-.19, -.05):
            torus(.0355, .0022, (0, y, 0), b, axis='y', seg=40, seg2=7); torus(.0065, .0016, (0, y, .0425), b, seg=16, seg2=7, axis='x')
        tube([(0, -.19, .046), (.03, -.17, .05), (.075, -.13, -.02), (.09, -.1, -.036), (.08, -.06, -.036), (.03, -.05, .045), (0, -.05, .047)], .0032, 'leather~.3#3a2014', 8, 6, flat=.55)
        # rolled chart tied with ribbon, for company
    with at(-.12, .13, .017, (0, 0, 34)):
        sheet(lambda u, v: ((.007+.009*u)*math.cos(u*TAU*2.6), (v-.5)*.26*(1-.02*math.sin(u*9)), (.007+.009*u)*math.sin(u*TAU*2.6)), 60, 4, 'paper#e0c890', .001); torus(.0168, .0028, m='cloth#a8282a', axis='y', seg=24, seg2=7, at_=(0, 0, 0)); bow(.05, 'cloth#a8282a', (0, 0, .0165), (0, 0, 90), loops=1)


@asset('fantasy', 'pirate-flag-skull', PI, 'jolly roger banner')
def _():
    [rock(rand(.2, .3), rand(.18, .24), rand(.12, .2), (.2*math.cos(a), .2*math.sin(a), 0), 'stone', (0, 0, rand(0, 90)), sub=3) for a in np.arange(7)*TAU/7]; rock(.36, .34, .26, m='stone', sub=3); [tuft(12, .2, .015, .06, at_=(.34*math.cos(a), .34*math.sin(a), 0)) for a in (.4, 2.4, 4.4)]
    tube([(0, 0, .1), (.006, 0, 1.0), (-.004, 0, 2.0), (0, 0, 3.02)], [.04, .036, .03, .025], 'walnut', 14, 4); [cord([(.041*math.cos(t), .041*math.sin(t), .5+z+.012*i) for t in np.arange(9)*TAU/9], .007, closed=True, sm=2) for z in (0, 1.0) for i in range(4)]
    lathe([(0, 0), (.03, 0), (.045, .02), (.03, .04), (.02, .05), (.05, .09), (.055, .12), (.035, .155), (.012, .175), (.006, .22), (0, .23)], (0, 0, 3.0), 'gold', 26, sm=2)
    # torn, wind-blown cloth; the badge is painted onto a second skin that follows every fold
    def W(u, v):
        t = u**.9
        tear = 1+(.05*math.sin(v*23)+.035*math.sin(v*51+1))*(u > .97)
        x = .03+1.55*u*tear
        return x, (.10*math.sin(u*8.5+v*1.4)+.035*math.sin(u*17-v*3))*t, 1.9+1.0*v-.16*u*u+.03*math.sin(u*6)*u*(v-.5)
    p = sheet(W, 72, 34, 'cloth~.6#1c1c20', .006); shade(p, np.clip(.72+.3*np.sin(p.V[:, 0]*5.6+p.V[:, 2]*1.4+1.3), .5, 1)[:, None])
    for v in (0, 1):
        tube([W(u, v) for u in np.linspace(0, .97, 40)], .006, 'cloth~.6#1c1c20', 6, 0)
    box(.03, .016, 1.02, (.035, 0, 1.89), 'canvas#8a7a5a'); [torus(.02, .005, (.012, 0, 1.93+i*.235), 'iron', axis='x', seg=14, seg2=6) for i in range(5)]
    for z in (1.93, 2.87):
        [cord([(.035*math.cos(t)+.0, .035*math.sin(t), z+.004*t) for t in np.linspace(0, TAU*2, 18)], .005, sm=2)]
    import manifold3d as mf
    X = lambda q: mf.CrossSection([np.asarray(q, float)])
    U0, V0 = .5, .56
    sk = X(circ(.2, 30, 0, .06, .19))+X(rrect(.2, .2, .05, 5, 0, -.12))
    for s in sides():
        e = circ(.056, 18, s*.082, .03, .062)
        sk -= X(e)
        sk += X(circ(.05, 14, s*.15, -.05, .06))
    sk -= X([(-.026, -.07), (.026, -.07), (0, -.015)])
    for x in (-.045, -.015, .015, .045):
        sk -= X([(x-.004, -.225), (x+.004, -.225), (x+.004, -.15), (x-.004, -.15)])
    bones = mf.CrossSection()
    for s in sides():
        a, b_ = np.array((-s*.33, -.33)), np.array((s*.33, -.14)); d = (b_-a)/np.linalg.norm(b_-a); n = np.array((-d[1], d[0]))*.022
        bones += X([a-n, b_-n, b_+n, a+n])
        for q in (a, b_):
            for t in sides():
                bones += X(circ(.034, 14, *(q+n*t*1.25)))
    art = (sk.translate((0, .02))+bones.offset(0)).simplify(.0008)
    vis = []
    # cut the badge along a fine grid so that it bends with the flag
    for gx in np.arange(-.44, .44, .04):
        c = X([(gx, -.5), (gx+.04, -.5), (gx+.04, .5), (gx, .5)]) ^ art
        for gz in np.arange(-.44, .44, .08):
            c2 = X([(gx, gz), (gx+.04, gz), (gx+.04, gz+.08), (gx, gz+.08)]) ^ c
            if not c2.is_empty():
                vis.append(c2)
    for s in sides():
        V, F = [], []
        for c2 in vis:
            po = [np.asarray(q) for q in c2.to_polygons()]
            t = mf.triangulate(po)
            q = np.vstack(po); k = len(V)
            for x, z in q:
                a = np.array(W(U0+x/1.55, V0+z))
                du, dv = np.array(W(U0+x/1.55+.004, V0+z))-a, np.array(W(U0+x/1.55, V0+z+.004))-a
                n = np.cross(du, dv); n /= np.linalg.norm(n)
                V.append(a-n*s*.0052*-1)
            F += [tuple(int(i)+k for i in (f if s < 0 else f[::-1])) for f in t]
        emit(V, F, 'cloth~.6#ece6d6', soft=70)


@asset('buildings', 'shipwreck-beached', PI+' survival-crafting', 'pirate ruin wooden hull')
def _():
    def beach(u, v):
        a = u*TAU; r = 5.2*(1+.05*math.sin(3*a)+.03*math.sin(7*a))*v
        x, y = r*math.cos(a), r*math.sin(a)*.95
        return x, y, .5-.62*v**2+.03*math.sin(x*3+y*2)*v*(1-v)*4+.012*math.sin(y*11+math.sin(x*2))*(1-v)
    p = sheet(beach, 84, 18, 'sand', 0); w = np.clip((np.hypot(p.V[:, 0], p.V[:, 1])-4.2)/.9, 0, 1)[:, None]; shade(p, 1-w*[.35, .38, .4])
    with at(0, 0, .42, (4, 14, 12), s=1.26):
        t = np.linspace(-3.4, 2.8, 14)
        W = lambda y: 1.45*max(.03, 1-(abs(y)/3.7)**2.4)
        gone = lambda s, y: s > 0 and -1.6 < y < 1.5
        with tone(.35, .1):
            for i, y in enumerate(t):
                w = W(y)
                for s in sides():
                    h = 1.95+.1*abs(y) if not gone(s, y) else .75+.55*((i*.618) % 1)
                    q = [(0, y, 0), (s*w*.68, y, .22), (s*w*.98, y, .9)]+([(s*w*1.02, y, h)] if h > 1 else [])
                    tube(q, [.1, .09, .075, .05], 'wood#7a6248', 8, 4); beam((s*w*.0, y, .1), (s*w*.7, y, .3), .14, .12, 'wood#6a543e') if w > .3 else None
            beam((0, -3.8, -.02), (0, 3.2, -.05), .24, .26, 'wood#5a4634'); tube([(0, -3.3, 0), (0, -3.95, .7), (0, -4.35, 2.45)], [.15, .14, .11], 'wood#5a4634', 10); tube([(0, -4.25, 2.2), (0, -5.0, 2.75), (0, -5.5, 3.0)], [.1, .08, .05], 'pine', 10)
            f = lambda y, z, s: s*W(y)*np.interp(z, [.0, .22, .95, 2.0], [.0, .7, 1.03, 1.06])
            for s in sides():
                for k in range(9):
                    z = .26+k*.2
                    for i in range(len(t)-1):
                        y0, y1 = t[i], t[i+1]
                        if (gone(s, y0) or gone(s, y1)) and k > 1+(i*7+k) % 3 or rand() < (.13 if k > 2 else .04):
                            continue
                        e = rand(0, .18) if rand() < .25 else -.02
                        dz = rand(-.012, .012)
                        hull([(f(y, z+q*.098, s)+s*o, y, z+dz+q*.093) for y in (y0+.01, y1-e*(y1-y0)-.01) for o in (.02, .07) for q in sides()], 'wood#7a6248')
                    if k in (3, 8):
                        [tube([(f(y, z+.1, s)+s*.075, y, z+.11) for y in t[a:b]], .045, 'wood#5a4634', 7, 2) for a, b in (((0, 14),) if s < 0 else ((0, 4), (11, 14)))]
            # surviving deck planks and beams
            for y in (-2.9, -2.3, -1.7, 1.9, 2.4):
                beam((-W(y), y, 1.45), (W(y), y, 1.45), .1, .1, 'wood#6a543e')
            for i in range(9):
                x = -.8+i*.2
                if rand() > .15:
                    box(.18, rand(.9, 1.4), .04, (x, -2.35, 1.5), 'driftwood', (0, 0, rand(-3, 3))) if abs(x) < W(-2.9) else None
                box(.18, .8, .04, (x, 2.2, 1.5), 'driftwood', (0, 0, rand(-4, 4))) if rand() > .25 else None
        [box(.02, .34, .3, (-W(y)*1.02-.08, y, 1.12), 'black', (0, 0, 0)) for y in (-1.3, 0, 1.3)]; [box(.05, .4, .06, (-W(y)*1.02-.09, y, 1.42), 'wood#5a4634') for y in (-1.3, 0, 1.3)]
        with at(0, -.4, .3, (10, -14, 0)):
            tube([(0, 0, 0), (0, .02, 2.2), (0, 0, 4.1)], [.18, .15, .11], 'pine', 14, 4); hull([(.1*math.cos(a), .1*math.sin(a), 4.05) for a in np.arange(8)*TAU/8]+[(.05, .03, 4.5), (-.03, -.02, 4.35), (.0, .06, 4.3)], 'pine'); [torus(.165, .02, (0, 0, z), 'iron', seg=20, seg2=6) for z in (.9, 2.2)]
            rod((-1.5, -.14, 3.35), (1.25, -.14, 3.55), .075, 'pine', .05); [cord([(.17*math.cos(q), -.05+.2*math.sin(q), 3.4+.03*i) for q in np.arange(8)*TAU/8], .018, closed=True, sm=2) for i in range(4)]
            def rag(u, v):
                l = 1.9*(.5+.38*abs(math.sin(u*8.3))+.12*math.sin(u*31))
                return -1.4+2.5*u, -.15+(.2*math.sin(u*6+v*2.5)+.1*math.sin(u*15))*v, 3.36+.2*u*.72-l*v
            p = sheet(rag, 56, 18, 'canvas#cbbd9c', .01); shade(p, np.clip(.8+.25*ripple(p.V, 3, 5), .5, 1)[:, None]); [cord([(-1.4+i*.28, -.14, 3.33+i*.02), (-1.4+i*.28, -.22, 3.43+i*.02), (-1.4+i*.28, -.06, 3.43+i*.02)], .01, closed=True, sm=3) for i in range(9)]
            for s in sides():
                ends = [(s*1.35, y, .7) for y in (.4, .9, 1.4)] if s < 0 else [(1.3, .9, .3)]
                [rod((0, 0, 3.9), e, .016, 'rope', seg=6) for e in ends]
                if s < 0:
                    for k in range(7):
                        g = .28+.09*k
                        P_ = [np.array((0, 0, 3.9))*(1-g)+np.array(e)*g for e in ends]; rod(P_[0], P_[-1], .011, 'rope', seg=5)
    barrel(.3, .8, (2.6, -2.1, .55), rot=(82, 0, 30)); barrel(.28, .75, (-2.7, 1.9, .2), rot=(8, 6, 0))
    with at(-2.9, -2.0, .16, (0, 8, 25)):
        [boards(.6, .42, 3, .03, (0, s*.24, 0), 'driftwood', vert=True, rot=(0, 0, 0 if s < 0 else 180)) for s in sides()]; [boards(.46, .42, 3, .03, (s*.3, 0, 0), 'driftwood', vert=True, rot=(0, 0, s*90)) for s in sides()]; boards(.62, .5, 4, .03, (0, 0, .4), 'driftwood', rot=(6, -9, 5))
    [tuft(16, .45, .025, .18, at_=(3.7*math.cos(a), 3.6*math.sin(a), .1)) for a in (.8, 1.2, 2.2, 3.9, 5.2)]; [rock(rand(.25, .6), rand(.2, .5), rand(.15, .35), (4.0*math.cos(a), 3.8*math.sin(a), .0), 'stone#7a7468', sub=2) for a in (.4, 2.7, 3.3, 4.6)]
    [box(rand(.6, 1.2), .16, .04, (x, y, .36), 'wood#7a6248', (rand(-8, 8), rand(-6, 6), a)) for x, y, a in ((1.9, -.8, 20), (2.3, .3, 75), (1.7, 1.4, -30), (-1.2, -3.3, 10))]
    with at(2.0, 2.6, .25, (74, 0, 40)):
        tube([(0, 0, 0), (0, 0, 1.0)], .045, 'rust', 9, 0); tube([(-.42, 0, .25), (-.3, 0, .05), (0, 0, -.04), (.3, 0, .05), (.42, 0, .25)], [.015, .05, .06, .05, .015], 'rust', 9, 4); tube([(-.3, 0, .85), (.3, 0, .85)], .03, 'rust', 8, 0); torus(.09, .02, (0, 0, 1.08), 'rust', axis='y', seg=18, seg2=7)


@asset('military', 'naval-cannon-carriage', PI+' '+WAR, 'pirate ship gun')
def _():
    r, k = 'wood#8a3426', 'blackiron'
    for s in sides():
        with tone(.18):
            [extr(q, .12, (s*.28, 0, 0), r, 'yz', b=.012) for q in ([(-.76, .16), (.7, .16), (.7, .38), (-.76, .38)], [(-.76, .386), (.41, .386), (.41, .5), (-.76, .5)], [(-.76, .506), (.12, .506), (.12, .585), (-.76, .7)])]
        for y, z in ((-.62, .27), (-.62, .55), (.3, .27), (.6, .27), (-.05, .44), (.33, .44)):
            bolt((s*.342, y, z), .02, 'x', k, s)
        box(.135, .05, .55, (s*.28, -.3, .165), k, b=.005); extr(spline([(-.41, .68), (-.38, .8), (-.3, .84), (-.22, .8), (-.19, .66), (-.23, .66), (-.25, .76), (-.3, .79), (-.35, .76), (-.37, .68)], 3, True), .1, (s*.28, 0, 0), k, 'yz', b=.006)
        for i, y in enumerate((-.5, .5)):
            with node(f"wheel_{'l' if s > 0 else 'r'}{i+1}", s*.42, y, .16):
                with tone(.25):
                    [extr(np.vstack([arc(.158, a+1, a+119, 14), [(0, 0)]]), .1, m='oak', plane='yz', b=.008) for a in (0, 120, 240)]
                lathe([(.156, -.045), (.166, -.045), (.166, .045), (.156, .045)], m=k, seg=36, axis='x'); cyl(.055, .13, m=k, axis='x', seg=22); [bolt((s*.052, .105*math.cos(a), .105*math.sin(a)), .011, 'x', k, s) for a in np.arange(6)*TAU/6]; box(.014, .024, .1, (s*.075, 0, 0), 'iron', (18, 0, 0), c=True)
        torus(.065, .014, (s*.385, .2, .42), k, axis='x', seg=22, seg2=9); lathe([(0, 0), (.035, 0), (.03, .012), (.016, .02), (.016, .03), (0, .03)], (s*.34, .2, .485), k, 16, (0, s*90, 0)); torus(.045, .011, (s*.37, .62, .3), k, axis='x', seg=18, seg2=8)
    [box(.92, .15, .13, (0, y, .11), r, b=.012) for y in (-.5, .5)]; box(.44, 1.2, .05, (0, .05, .24), r); box(.44, .1, .2, (0, -.62, .25), r)
    # quoin wedge under the breech
    hull([(x, y, z) for x in (-.09, .09) for y, z in ((.12, .5), (.5, .5), (.12, .6), (.5, .53))], 'oak'); lathe([(.01, 0), (.012, .05), (.026, .09), (0, .11)], (0, .48, .515), 'oak', 14, (-90, 0, 0)); box(.3, .5, .03, (0, .3, .47), r)
    with node('barrel', 0, -.3, .76, (-4, 0, 0)):
        lathe([(0, -1.0), (.03, -.995), (.062, -.97), (.07, -.935), (.055, -.9), (.05, -.875), (.09, -.86), (.15, -.835), (.2, -.8), (.216, -.785), (.216, -.755), (.2, -.74), (.196, -.7), (.205, -.69), (.205, -.67), (.194, -.66), (.182, -.3), (.192, -.29), (.192, -.265), (.18, -.255), (.176, -.02), (.187, -.01), (.187, .02), (.172, .03), (.15, .5), (.158, .51), (.158, .53), (.147, .54), (.13, .8), (.14, .81), (.14, .83), (.13, .84), (.135, .92), (.165, .98), (.17, 1.01), (.16, 1.045), (.13, 1.06), (.092, 1.06), (.088, 1.04), (.085, .5), (0, .48)], (0, 0, 0), k, 48, (90, 0, 0))
        cyl(.06, .7, m=k, axis='x', seg=26); [cyl(.075, .03, (s*.215, 0, 0), k, axis='x', seg=26) for s in sides()]; box(.07, .1, .02, (0, .7, .195), k, b=.006); cyl(.009, .012, (0, .7, .214), 'black', seg=10); [tube([(s*.05, .33, .165), (s*.05, .3, .225), (s*.05, .1, .225), (s*.05, .06, .165)], .016, k, 10, 4) for s in sides()]
        extr(star(5, .05, .02), .012, (0, -.22, .158), 'bronze', 'xy', b=.002); torus(.065, .008, (0, -.22, .163), 'bronze', seg=28, seg2=7)
    for x, y, z in ((.72, 0, .085), (.9, .02, .085), (.81, .155, .085), (.81, .06, .23)):
        ball(.087, (x, y, z), k, seg=28, rows=18)
    P = [(.385, .2, .36), (.55, .42, .06), (.42, .8, .02), (0, .98, .02), (0, .73, .72), (0, .98, .025), (-.42, .8, .02), (-.55, .42, .06), (-.385, .2, .36)]
    cord(P[:4], .019); cord(P[5:], .019); [cord([(.385*s, .2+.02*i, .36+.1*q), (s*.43, .2+.02*i, .4)][::1], .012, sm=1) for s in sides() for i in (0,) for q in (0,)]
    with at(-.72, -.1, .025, (0, 0, 8)):
        rod((0, -.8, 0), (0, .7, 0), .016, 'pine'); lathe([(0, 0), (.055, .005), (.06, .02), (.06, .13), (.05, .14), (0, .14)], (0, -.94, .035), 'fur#b8a888', 22, (-90, 0, 0)); cyl(.05, .1, (0, .72, .03), 'walnut', axis='y')
    with at(-.62, .55, 0):
        lathe([(0, 0), (.12, 0), (.14, .24), (.128, .24), (.108, .02), (0, .02)], m='oak', seg=26); [torus(r, .007, (0, 0, z), 'iron', seg=28, seg2=6) for r, z in ((.125, .05), (.137, .2))]; cyl(.127, .01, (0, 0, .19), 'liquid#4a7a88', seg=24); cord([(-.135, 0, .23), (-.07, .05, .33), (.07, .05, .33), (.135, 0, .23)], .008)


@asset('nature', 'message-in-bottle', PI+' point-and-click-adventure', 'beach sand letter')
def _():
    def sand(u, v):
        a = u*TAU; r = .25*(1+.05*math.sin(3*a+1)+.03*math.sin(5*a))*v
        x, y = r*math.cos(a), r*math.sin(a)
        d = abs((x-.0)*math.sin(.61)*1.0-(y-.02)*-math.cos(.61)*0-(x*math.cos(.61)+(y-.02)*math.sin(.61)))
        k = x*math.cos(.61)+(y-.02)*math.sin(.61)
        return x, y, .034*(1-v**2.4)+.0022*math.sin(y*95+3*math.sin(x*22))*(1-v)*2+.008*math.exp(-((abs(k)-.05)/.014)**2)*(abs(y) < .15)*(1-v**3)
    p = sheet(sand, 90, 30, 'sand', 0); w = np.clip((np.hypot(p.V[:, 0], p.V[:, 1])-.19)/.05, 0, 1)[:, None]; shade(p, 1-w*[.3, .34, .38])
    with at(0, .02, .062, (5, 0, 35)):
        lathe([(0, .012), (.014, .006), (.03, 0), (.0365, .003), (.038, .012), (.0385, .128), (.036, .146), (.027, .166), (.0165, .183), (.0132, .198), (.0126, .226), (.0158, .228), (.0165, .234), (.0158, .24), (.0128, .242), (.0104, .24), (.0104, .2), (.0135, .186), (.024, .166), (.033, .146), (.0355, .126), (.0355, .016), (.02, .012), (0, .016)], (0, .11, 0), 'glass#a8d0c0', 44, (90, 0, 0))
        lathe([(0, 0), (.0098, 0), (.0103, .018), (.0122, .024), (.0122, .034), (.011, .037), (0, .037)], (0, -.113, 0), 'wood~.25#c89a68', 20, (90, 0, 0)); cord([(.0135*math.cos(t), -.098-.0021*t/TAU*1.0, .0135*math.sin(t)) for t in np.linspace(0, TAU*4, 48)], .0013, sm=0)
        with at(0, .04, -.017):
            sheet(lambda u, v: ((.006+.0095*u)*math.cos(u*TAU*2.4+1), (v-.5)*.118*(1-.03*math.sin(u*6)), (.006+.0095*u)*math.sin(u*TAU*2.4+1)), 56, 4, 'paper#e8d5a2', .0008); torus(.0162, .0022, m='cloth#c83028', axis='y', seg=24, seg2=8); cyl(.007, .0035, (0, -.0, .0175), 'wax#a8202a', seg=18); ball(.003, (0, 0, .021), 'wax#a8202a', s=(1, 1, .5), seg=10, rows=6)
    # starfish with a ridged, pimpled skin
    with at(.13, -.1, .021, (0, 4, 10)):
        P = [E((0, 0, .001), (.016, .016, .009), '#e06a30')]+[L([(0, 0, .004), (.02*math.cos(a), .02*math.sin(a), .005), (.038*math.cos(a+.12), .038*math.sin(a+.12), .002), (.05*math.cos(a+.3), .05*math.sin(a+.3), .001)], [.011, .0095, .006, .0022], '#e06a30', .006) for a in np.arange(5)*TAU/5]
        s_ = sculpt(P, .006, 80, 'skin~3#ffffff', relief=lambda V, N: .0007*np.clip(ripple(V, 420, 3), 0, 1)*(N[:, 2] > .2), paint=lambda V, N, T: T*(1+.5*np.clip(ripple(V, 420, 3), 0, 1))[:, None]); [ball(.0013, (.0095*r*math.cos(a+.05*r), .0095*r*math.sin(a+.05*r), .0125-.0021*r), 'skin#f8c8a0', seg=6, rows=4) for a in np.arange(5)*TAU/5 for r in (1, 2, 3, 3.9)]
    # scallop, spiral shell, pebbles, driftwood and beach grass
    with at(-.135, -.075, .019, (14, 0, 30)):
        sheet(lambda u, v: ((.004+.031*v)*math.sin((u-.5)*2.5)*1.02, -(.004+.036*v)*math.cos((u-.5)*2.5)+.012, .011*math.sin(math.pi*min(1, v*.8+.12))+.0013*math.cos(u*TAU*9)*v), 72, 9, 'ceramic#f0d0bc', .0016); [box(.011, .006, .003, (s*.007, .009, 0), 'ceramic#f0d0bc', b=.001) for s in sides()]
    with at(.07, .15, .021, (74, 0, 60)):
        P = [((.014*(1-t)**1.1)*math.cos(t*TAU*4.4), (.014*(1-t)**1.1)*math.sin(t*TAU*4.4), .05*t) for t in np.linspace(0, .98, 70)]; tube(P, list(.0125*(1-np.linspace(0, .97, 70))**1.0+.0008), 'ceramic#d8a888', 10, 0)
    [rock(rand(.008, .022), rand(.008, .018), rand(.005, .012), (.2*math.cos(a)*q, .2*math.sin(a)*q, .02*(1-q**2.4)+.006), pick('stone#8a8a88', 'stone#a89c8c', 'stone#6a6e74'), sub=2) for a, q in ((.3, .8), (.9, .95), (1.9, .85), (2.6, .7), (2.8, .95), (3.6, .9), (4.4, .75), (5.2, .95), (5.6, .8))]
    tube([(-.2, .06, .018), (-.14, .12, .024), (-.06, .17, .02), (-.03, .2, .014)], [.006, .009, .008, .003], 'driftwood', 9, 5); tube([(-.12, .135, .024), (-.13, .165, .035), (-.15, .18, .037)], [.005, .004, .0015], 'driftwood', 7)
    [tuft(14, .075, .005, .015, at_=(x, y, .012), tint=('#7a8a3a', '#c8c070')) for x, y in ((-.18, -.0), (.16, .1), (.19, -.0))]


# ---- school and laboratory
SC = 'life-sim escape-room-and-hidden-object visual-novel'
LB = 'first-person-puzzle escape-room-and-hidden-object survival-horror'


@asset('home', 'school-desk-chair', SC, 'classroom furniture student')
def _():
    w, st = 'wood~.6#c8a070', 'paint#5a6a74'
    for s in sides():
        tube([(s*.29, .2, .012), (s*.29, .19, .3), (s*.285, .17, .68)], .0135, st, 12, 4); tube([(s*.29, -.2, .012), (s*.29, -.19, .3), (s*.285, -.17, .68)], .0135, st, 12, 4); tube([(s*.29, -.19, .13), (s*.29, .19, .13)], .011, st, 10, 0)
        [lathe([(0, 0), (.019, 0), (.02, .006), (.0165, .03), (0, .03)], (s*.29, y, 0), 'rubber', 18) for y in (-.2, .2)]
        tube([(s*.18, -.4, .012), (s*.175, -.42, .3), (s*.17, -.44, .405), (s*.17, -.5, .415), (s*.17, -.74, .412), (s*.17, -.81, .45), (s*.165, -.845, .62), (s*.165, -.885, .8)], .0115, st, 12, 4); tube([(s*.185, -.86, .012), (s*.175, -.78, .3), (s*.17, -.72, .405)], .0115, st, 12, 3)
        [lathe([(0, 0), (.0165, 0), (.0175, .005), (.014, .026), (0, .026)], (s*x, y, 0), 'rubber', 18) for x, y in ((.18, -.4), (.185, -.86))]
        tube([(s*.36, -.19, .62), (s*.375, -.19, .6), (s*.375, -.19, .57), (s*.36, -.19, .57)], .004, 'steel', 8)
    tube([(-.29, .19, .13), (.29, .19, .13)], .011, st, 10, 0); tube([(-.175, -.42, .28), (.175, -.42, .28)], .009, st, 10, 0)
    # laminated top with a rounded lip, pencil groove, ink scratches and a gum-stuck underside
    g = 'wood~.6#b98d5c'
    carve(lambda: extr(rrect(.68, .47, .035, 6), .02, (0, 0, .702), w, 'xy', b=.006, grain='x'), lambda: extr(rrect(.44, .016, .007, 5, 0, .195), .02, (0, 0, .716), w, 'xy', b=0)); extr(rrect(.684, .474, .036, 6), .009, (0, 0, .7065), 'wood~.6#8a6238', 'xy', b=.003, grain='x'); extr(rrect(.66, .45, .03, 6), .01, (0, 0, .692), g, 'xy', b=.002)
    rod((-.13, .195, .723), (.05, .195, .723), .004, 'gloss#f0b820', seg=6); rod((.05, .195, .723), (.062, .195, .723), .004, 'wood#e0c090', .0008, 6); [box(.0012, rand(.02, .05), .0006, (rand(-.3, .3), rand(-.18, .1), .7219), g, (0, 0, rand(0, 180)), b=0) for _ in range(9)]
    box(.56, .38, .004, (0, .005, .555), st, b=.001); [box(.004, .38, .13, (s*.28, .005, .556), st, b=.001) for s in sides()]; box(.56, .004, .13, (0, .193, .556), st, b=.001); tube([(-.28, -.185, .56), (.28, -.185, .56)], .005, st, 8, 0)
    # moulded plywood seat and back, riveted
    sheet(lambda u, v: ((u-.5)*.4*(1-.12*v), -.4-.4*v, .432-.018*math.sin(math.pi*u)*math.sin(math.pi*min(1, v*1.15))-.02*(v < .1)*(1-v*10)+.012*v), 20, 16, w, .013); sheet(lambda u, v: ((u-.5)*.38*(1-.06*v), -.838-.045*v+.028*math.sin(math.pi*u)*-1+.02, .62+.18*v+.012*math.sin(math.pi*u)*v), 20, 8, w, .012)
    [ball(.007, (s*q, y, z), 'steel', s=(1, 1, .5), seg=10, rows=6) for s in sides() for q, y, z in ((.15, -.48, .435), (.145, -.72, .44))]; [ball(.007, (s*.15, -.832-.02*k, .66+.09*k), 'steel', s=(1, .5, 1), seg=10, rows=6) for s in sides() for k in (0, 1)]
    def book(x, y, z, a, c, w_=.19, d=.26, t=.022):
        with at(x, y, z, (0, 0, a)):
            box(w_-.008, d-.01, t-.004, (.002, 0, .002), 'paper#efe8d4', b=0); [box(w_, d, .002, (0, 0, q), 'canvas~.4'+c, b=.0008) for q in (0, t-.002)]; tube([(-w_/2, -d/2, t/2), (-w_/2, d/2, t/2)], t/2, 'canvas~.4'+c, 10, 0, flat=.35); box(w_*.6, .012, .0008, (0, d*.25, t), 'gold', b=0); box(w_*.4, .006, .0008, (0, d*.2, t), 'gold', b=0)
    book(-.1, -.02, .722, 8, '#3f6fa8'); book(.05, .03, .56, 5, '#a8483a'); book(.045, .025, .583, -6, '#4a7a4a', .18, .24)
    with at(.16, -.03, .7222, (0, 0, -8)):
        box(.17, .24, .003, m='paper#f6f2e4', b=.0006); [box(.15, .0008, .0004, (.004, -.1+i*.012, .003), 'paper#8ab0d0', b=0) for i in range(18)]; box(.0008, .235, .0004, (-.062, 0, .003), 'paper#d86a6a', b=0); [torus(.005, .0007, (-.085, -.11+i*.012, .002), 'steel', axis='y', seg=10, seg2=5) for i in range(19)]
        for k in range(6):
            tube([(-.05+.012*j, .098-.024*k+.002*math.sin(j*2.7+k)*2, .0036) for j in range(3+(k*3) % 7)], .0005, 'black', 4, 3)


@asset('home', 'blackboard-classroom', SC, 'school chalk teacher')
def _():
    k = 'wood~.7#9c6d3e'
    for s in sides():
        lathe([(.036, 0), (.042, .03), (.032, .06), (.03, .5), (.034, .55), (.03, .6), (.03, 1.6), (.04, 1.64), (.04, 1.72), (.022, 1.76), (.034, 1.8), (.036, 1.83), (.02, 1.87), (0, 1.88)], (s*1.14, 0, .12), k, 22); extr(spline([(-.33, 0), (-.27, 0), (-.2, .05), (0, .06), (.2, .05), (.27, 0), (.33, 0), (.33, .035), (.2, .12), (.06, .15), (-.06, .15), (-.2, .12), (-.33, .035)], 3, True), .06, (s*1.14, 0, .05), k, 'yz', b=.012)
        [(cyl(.028, .025, (s*1.14, y, .028), 'rubber', axis='x', seg=18), box(.03, .05, .02, (s*1.14, y, .045), 'steel', b=.004)) for y in (-.3, .3)]; cyl(.045, .02, (s*1.1, 0, 1.36), 'brass', axis='x'); [cyl(.012, .06, (s*1.18, 0, 1.36), 'brass', axis='x'), ball(.022, (s*1.215, 0, 1.36), 'brass')]

    beam((-1.1, 0, .24), (1.1, 0, .24), .05, .07, k)
    with node('board', 0, 0, 1.36):
        p = box(2.06, .03, 1.08, (0, 0, -.54), 'stone~.3#2f4a3c', b=0)
        for s in sides():
            box(.075, .06, 1.2, (s*1.055, 0, -.6), k, b=.012); box(2.04, .06, .075, (0, 0, s*.5625-.0375), k, b=.012); box(.02, .066, 1.05, (s*1.01, 0, -.525), 'wood~.7#7a4f2a', b=.004)
        [box(.05, .07, .05, (s*1.055, 0, t*.56), 'brass', c=True, b=.006) for s in sides() for t in sides()]
        box(1.95, .09, .02, (0, -.07, -.6), k, b=.005); box(1.95, .012, .035, (0, -.112, -.6), k, b=.004)
        Y = -.0165
        def chalk(P, m='paint#f2f0e8', r=.0055, sm=4, c=False):
            # a stroke with the uneven pressure of a hand
            q = spline(P, sm, c); q = np.array([(x+.002*math.sin(i*1.7), Y, z+.002*math.sin(i*2.3)) for i, (x, z) in enumerate(q)]); tube(q, [r*(.75+.25*math.sin(i*1.3)) for i in range(len(q))], m, 5, 0, c, flat=.35)
        def word(s, x, z, h, m='paint#f2f0e8', r=.0055):
            for ch in s:
                for st in GLYPH.get(ch, '').split():
                    chalk([(x+int(st[i])*h/6, z+int(st[i+1])*h/6) for i in range(0, len(st)-1, 2)], m, r, 2)
                x += h*.95 if ch != ' ' else h*.5
        word('ABC', -.92, .24, .2); word('E=MC', -.92, -.08, .16, 'paint#f4e08a'); word('2', -.29, .02, .08, 'paint#f4e08a'); word('2+3', -.92, -.36, .15, 'paint#f2b0c0'); chalk([(-.46, -.26), (-.36, -.26)], 'paint#f2b0c0'); chalk([(-.46, -.3), (-.36, -.3)], 'paint#f2b0c0'); word('5', -.3, -.36, .15, 'paint#f2b0c0')
        [chalk([(-.755, z), (-.67, z)], 'paint#f4e08a', sm=1) for z in (-.02, .015)]
        # solar system, triangle and a graph
        c = np.array((.42, .2)); [chalk([(c[0]+r*math.cos(a), c[1]+r*.5*math.sin(a)) for a in np.arange(14)*TAU/14], r=.0025, c=True, sm=3) for r in (.12, .21, .31)]; extr(circ(.045, 20, *c), .004, (0, Y, 0), 'paint#f4d860', b=0); [extr(circ(r2, 14, c[0]+r*math.cos(a), c[1]+r*.5*math.sin(a)), .004, (0, Y, 0), 'paint'+m, b=0) for r, r2, a, m in ((.12, .014, .7, '#e8a080'), (.21, .022, 3.6, '#8ac8f0'), (.31, .03, 5.4, '#e0b080'))]
        chalk([(.12, -.42), (.12, -.1)], sm=1); chalk([(.1, -.4), (.5, -.4)], sm=1); chalk([(.12, -.4), (.2, -.36), (.3, -.27), (.38, -.12)], 'paint#8ac8f0'); chalk([(.62, -.4), (.92, -.4), (.62, -.12), (.62, -.4)], 'paint#a8e0a0', sm=1); chalk([(.62, -.36), (.66, -.36), (.66, -.4)], 'paint#a8e0a0', .003, 1)
        for i in range(7):
            x, z = rand(-.8, .8), rand(-.4, .4); q = box(rand(.2, .4), .0008, rand(.05, .09), (x, -.0152-i*.00015, z), 'stone~.3#354f42', (0, rand(-25, 25), 0), b=0)
        for i, m in enumerate(('#f2f0e8', '#f4e08a', '#f2b0c0', '#8ac8f0')):
            with at(-.55+i*.08, -.07, -.572, (0, 0, rand(-25, 25))):
                lathe([(0, -.035), (.007, -.034), (.0075, -.02), (.0075, .03), (.004, .036), (0, .036)], m='paper'+m, seg=14, axis='x')
        with at(.45, -.068, -.58, (0, 0, 4)):
            box(.16, .055, .022, (0, 0, .018), 'wood~.4#b08050', b=.006); boards(.155, .05, 6, .02, m='cloth~.5#5a5a62', along='y', gap=.002)
    with at(.95, -.08, .73, (0, 0, 0)):
        pass


@asset('home', 'globe-desk-world', SC+' grand-strategy', 'earth geography map')
def _():
    mh = 'mahogany'
    lathe([(0, 0), (.108, 0), (.11, .006), (.104, .013), (.095, .015), (.09, .022), (.06, .026), (.036, .034), (.024, .046), (.02, .06), (.026, .068), (.026, .074), (.014, .08), (0, .08)], m=mh, seg=48, sm=2); [torus(r, .0016, (0, 0, z), 'brass', seg=48, seg2=7) for r, z in ((.1, .0145), (.026, .071))]
    q = [(.166*math.sin(t), 0, .246-.166*math.cos(t)) for t in np.linspace(-.42, math.pi-.3, 40)]
    loft([[tuple(np.array((0, 0, .246))+(np.array(p)-[0, 0, .246])*k+[0, y, 0]) for y, k in ((-.007, .975), (.007, .975), (.0075, 1), (.007, 1.025), (-.007, 1.025), (-.0075, 1))] for p in q], 'brass', soft=30)
    for i in range(37):
        t = -.36+i*(math.pi-.02)/37
        with at(.166*math.sin(t), -.0076, .246-.166*math.cos(t), (0, 90-math.degrees(t)+0, 0)):
            box(.004 if i % 3 else .0065, .0006, .0006, m='black', c=True, b=0)
    with node('globe', 0, 0, .246, (0, 20, 0)):
        R = .15
        for s in sides():
            lathe([(.003, 0), (.011, 0), (.009, .005), (.005, .008), (.005, .014), (.008, .018), (0, .024)], (0, 0, s*.1495), 'brass', 20, (0 if s > 0 else 180, 0, 0))
        # hand-plotted coastlines (longitude, latitude), cut cleanly into the ball
        LAND = [[int(x) for x in s.split()] for s in (
            '-168 66 -156 71 -130 70 -110 68 -95 69 -85 69 -81 64 -94 59 -92 57 -82 55 -79 52 -79 55 -77 62 -70 61 -65 58 -56 53 -60 50 -66 50 -65 47 -61 46 -70 43 -74 40 -76 35 -81 31 -80 25 -82 29 -90 30 -97 28 -97 22 -94 18 -91 19 -90 21 -87 21 -88 16 -83 15 -83 10 -79 9 -77 8 -80 7 -85 10 -92 14 -105 20 -110 27 -114 31 -110 23 -116 30 -121 35 -124 41 -124 48 -131 55 -140 60 -150 60 -160 56 -165 61',
            '-77 8 -72 12 -62 10 -51 4 -50 0 -35 -6 -39 -14 -41 -22 -48 -26 -54 -34 -58 -38 -65 -42 -66 -48 -69 -54 -74 -52 -74 -42 -71 -30 -70 -18 -76 -14 -81 -5 -80 1',
            '-73 78 -60 82 -30 83 -18 79 -22 70 -40 65 -44 60 -51 64 -54 70 -60 76',
            '-6 35 10 37 11 33 20 31 32 31 35 27 43 12 51 12 41 -2 40 -15 35 -24 32 -29 26 -34 18 -34 12 -17 13 -5 9 3 4 6 -8 4 -13 8 -17 14 -17 21 -10 30',
            '-9 37 -9 43 -1 44 -4 48 4 52 9 55 9 58 11 54 20 54 24 59 30 60 23 61 25 65 17 61 16 56 11 59 5 60 14 68 26 71 41 67 34 66 38 64 45 67 60 69 68 73 80 73 104 78 113 74 140 73 160 70 180 69 178 64 163 61 163 56 157 51 156 58 143 59 135 54 141 52 139 47 131 43 127 39 129 35 126 35 125 39 118 39 122 37 119 35 122 30 117 23 108 21 106 19 109 12 105 9 100 13 103 2 98 8 98 16 94 16 91 22 86 20 80 15 80 10 77 8 73 17 72 21 67 25 57 26 50 30 48 30 51 25 56 25 59 22 52 16 44 12 39 21 35 28 36 36 27 37 27 40 41 41 39 47 31 46 28 41 24 38 20 40 13 45 18 40 16 38 10 44 3 43 0 39 -5 36',
            '114 -22 122 -17 130 -12 137 -12 136 -15 140 -17 142 -11 146 -19 153 -26 150 -37 144 -39 138 -35 131 -31 124 -33 115 -34',
            '-5 50 1 51 0 54 -3 59 -6 57 -4 54', '-24 65 -22 66 -14 65 -18 63', '44 -25 44 -17 49 -12 50 -16 47 -25', '130 32 136 34 141 36 142 42 145 43 141 45 139 38 132 35', '109 1 117 7 119 5 116 -4 110 -3', '95 5 104 -2 106 -6 102 -4', '131 -1 141 -3 150 -10 143 -9 138 -8 133 -4', '173 -35 178 -38 167 -46 170 -42', '120 18 126 8 124 7 120 14')]
        def land(d):
            la = np.degrees(np.arcsin(np.clip(d[:, 2], -1, 1))); lo = (np.degrees(np.arctan2(d[:, 1], d[:, 0]))+130+180) % 360-180; k = np.cos(np.radians(la)); best = -np.minimum(np.abs(la+90)-17-2*waves(d, 6, 2), 40)
            for s in LAND:
                q = np.array(s, float).reshape(-1, 2); e = np.roll(q, -1, 0)-q; dx, dy = lo[:, None]-q[:, 0], la[:, None]-q[:, 1]; t = np.clip((dx*e[:, 0]+dy*e[:, 1])/(e**2).sum(1), 0, 1)
                dist = np.sqrt((((dx-t*e[:, 0])*k[:, None])**2+(dy-t*e[:, 1])**2).min(1)); y0, y1 = dy > 0, dy-e[:, 1] > 0
                hit = (y0 != y1) & (dx < e[:, 0]*dy/np.where(e[:, 1] == 0, 1e-9, e[:, 1])); best = np.maximum(best, np.where(hit.sum(1) % 2, dist, -dist))
            return best
        V, F = ico(5 if S.size else 2); V, Fl, Fs = isocut(V, F, land(V)); V /= np.linalg.norm(V, axis=1)[:, None]; k = land(V); la = np.abs(np.degrees(np.arcsin(np.clip(V[:, 2], -1, 1))))
        col = lin('#5f9a4a')+(lin('#d8b868')-lin('#5f9a4a'))*np.clip((1-np.abs(la-23)/14)*(.7+1.2*waves(V, 3, 8)), 0, 1)[:, None]; col = col+(lin('#a88a5a')-col)*np.clip(waves(V, 6, 5)*1.6-.3, 0, .8)[:, None]; col = col+(lin('#eef2f0')-col)*np.clip((la-66+5*waves(V, 5, 1))/6, 0, 1)[:, None]; col *= (1-.5*np.exp(-np.clip(k, 0, 9)/.7))[:, None]
        emit(V*(R*(1+.006*np.clip(k/1.5, 0, 1)*(1+.5*waves(V, 14, 6))))[:, None], Fl, 'gloss#ffffff', soft=80, tint=np.clip(col, 0, 1))
        emit(V*R, Fs, 'gloss#ffffff', soft=80, tint=np.clip(lin('#2a6ca8')*(1+.55*np.exp(np.clip(k, -40, 0)/1.1))[:, None], 0, 1))
        for i in range(12):
            a = i*TAU/12; tube([(R*1.0015*math.cos(e)*math.cos(a), R*1.0015*math.cos(e)*math.sin(a), R*1.0015*math.sin(e)) for e in np.linspace(-1.45, 1.45, 30)], .00045, 'gloss#1c4a78', 4, 0)
        [torus(R*1.0015*math.cos(math.radians(e)), .0009 if e == 0 else .00045, (0, 0, R*1.0015*math.sin(math.radians(e))), 'gloss#c8a040' if e == 0 else 'gloss#1c4a78', seg=60, seg2=5) for e in (-60, -30, 0, 30, 60)]


@asset('home', 'school-backpack-books', SC, 'bag student')
def _():
    c, d, tr = '#3a6ab0', '#2b4f88', '#e8a030'
    m, m2 = 'denim~.8#ffffff', 'denim~.8'+d
    P = [B((0, 0, .2), (.32, .17, .4), .075, c), E((0, .0, .37), (.135, .075, .075), c, .04), B((0, -.095, .13), (.26, .08, .2), .035, d, .008), B((0, -.105, .31), (.2, .04, .1), .02, c, .012)]
    P += mir(B((.175, 0, .13), (.05, .12, .19), .025, d, .01))
    fold = lambda V, N: .0035*ripple(V, 22, 4, (1, 1, .5))+.003*ripple(V, 45, 8, (.5, 1, 1))*np.exp(-((V[:, 2]-.05)/.06)**2)
    sk = sculpt(P, .02, 96, m, relief=fold, tol=.2)
    for x, y, z, w_, h_ in ((0, -.14, .13, .112, .078), (0, -.13, .31, .084, .036)):   # top-stitched pocket edges
        o = [(x+a, y, z+b) for a, b in rrect(w_*2, h_*2, .02, 4)]; seam(sk, spline(o, 3, True), .0009, 'leaf#d8c49a', pitch=.0085, closed=True)
    for s in sides():
        seam(sk, [(s*.145, -.09, z) for z in np.linspace(.24, .36, 9)], .0009, 'leaf#d8c49a', pitch=.0085)
    # zips with teeth and pulls, piping, webbing, haul loop
    def zipp(Q, n):
        tube(Q, .0055, 'cloth~.3#1c2536', 6, 0, flat=.5); q = np.array(Q); l = np.linspace(0, len(q)-1, n); [box(.0035, .004, .002, tuple(np.array([np.interp(t, range(len(q)), q[:, j]) for j in range(3)])+[0, -.0025, 0]), 'brass', b=0) for t in l]
    main = spline([(-.162, .0, .1), (-.163, -.012, .26), (-.135, -.02, .375), (-.07, -.03, .437), (0, -.03, .45), (.07, -.03, .437), (.135, -.02, .375), (.163, -.012, .26), (.162, 0, .1)], 7); tube(main, .0062, 'cloth~.3#1c2536', 7, 0, flat=1.4); tube([p+[0, -.012, 0] for p in main], .0035, 'cloth~.3'+tr, 6, 0)
    zipp([(x, -.1355-.0*x, .222+.004*math.cos(x*12)) for x in np.linspace(-.115, .115, 18)], 44); zipp([(x, -.1275, .352) for x in np.linspace(-.085, .085, 10)], 32)
    for x, y, z in ((.105, -.142, .22), (.075, -.134, .35), (.15, -.03, .33)):
        box(.008, .004, .012, (x, y, z-.006), 'brass', b=.001); torus(.004, .001, (x, y-.002, z-.011), 'brass', axis='y', seg=12, seg2=5); tube([(x, y-.003, z-.014), (x+.002, y-.005, z-.045)], .0025, 'cloth~.3'+tr, 6, 0)
    tube([(-.035, .045, .425), (-.03, .045, .475), (0, .045, .488), (.03, .045, .475), (.035, .045, .425)], .009, m2, 10, 4, flat=.6)
    for s in sides():
        sheet(lambda u, v, s=s: (s*(.055+.035*math.sin(u*2.4))+(v-.5)*.05*(1-.45*(u > .75)*(u-.75)*4), .075+.075*math.sin(u*math.pi)**.8, .41-.33*u), 18, 3, m2, .014); box(.036, .012, .022, (s*.09, .115, .085), 'black', b=.003); tube([(s*.09, .11, .09), (s*.12, .09, .05), (s*.145, .06, .03)], .008, 'cloth~.3#1c2536', 7, 4, flat=.25)
        box(.034, .003, .2, (s*.08, -.138, .035), 'cloth~.3#1c2536', b=0) if False else None
    box(.07, .004, .045, (0, -.1395, .125), 'leather~.3#a8703a', b=.001); extr(star(5, .015, .0065), .003, (0, -.143, .147), 'brass', b=.0005)
    torus(.009, .0016, (-.12, -.139, .2), 'steel', axis='y', seg=16, seg2=6); ball(.016, (-.121, -.143, .165), 'gloss#f0c030', seg=20, rows=13); eyes(.005, -.1575, .169, .0022); tube([(-.127, -.158, .162), (-.121, -.1595, .159), (-.115, -.158, .162)], .0009, 'black', 5, 3)
    with at(-.2, -.02, .06):
        lathe([(0, 0), (.03, 0), (.032, .01), (.032, .13), (.026, .15), (.02, .155), (.02, .165), (0, .165)], m='gem#5ab0d8', seg=30); lathe([(.0205, 0), (.023, 0), (.023, .02), (.012, .026), (.011, .04), (0, .042)], (0, 0, .16), 'plastic#e8e8ec', 24, flute=(16, .02)); lathe([(.0325, .05), (.0332, .05), (.0332, .1), (.0325, .1)], m='plastic'+tr, seg=30)
    for i, (co, a, w, t) in enumerate((('#b8443a', 5, .18, .034), ('#d8a030', -8, .17, .028), ('#4a8a58', 12, .16, .03))):
        z = (0, .034, .062)[i]
        with at(.35, -.02, z, (0, 0, a)):
            box(w-.01, .235, t-.006, (.003, 0, .003), 'paper#efe8d4', b=0); [box(w, .25, .003, (0, 0, q), 'canvas~.35'+co, b=.001) for q in (0, t-.003)]; tube([(-w/2, -.125, t/2), (-w/2, .125, t/2)], t/2, 'canvas~.35'+co, 12, 0, flat=.4); [torus(t*.5, .0012, (-w/2, y, t/2), 'gold', axis='y', seg=20, seg2=5) if False else box(.0025, .003, t*.7, (-w/2-t*.19, y, t*.15), 'gold', b=0) for y in (-.09, -.08, .08, .09)]
            box(.0015, .008, .0008, (w*.3, .0, t), 'gold', b=0); box(w*.62, .15, .0008, (.005, .0, t), 'gold', b=0) if i == 2 else None
    # apple with a proper dimple, blushed skin, stalk and leaf
    with at(.35, -.02, .092):
        p = lathe([(0, .008), (.012, .002), (.022, .0), (.034, .012), (.0405, .032), (.041, .045), (.035, .061), (.02, .0685), (.008, .064), (0, .056)], m='gloss#ffffff', seg=40, sm=4, flute=(5, .015)); shade(p, lin('#c0281e')+(lin('#d8a83a')-lin('#c0281e'))*np.clip(.9*np.clip(ripple(p.V, 40, 3, (1, 1, .15)), 0, 1)+np.exp(-((p.V[:, 2]-p.V[:, 2].max())/.012)**2)*.6, 0, 1)[:, None]); tube([(0, 0, .056), (.002, 0, .072), (.006, .002, .084)], [.0014, .0013, .0022], 'bark~.2#5f4a35', 7); leaf(.034, .018, (.002, 0, .073), 'leaf#5b9a38', (0, -22, 30), t=.0006, n=8)


@asset('home', 'microscope-lab', LB, 'science optical')
def _():
    w, d, st = 'paint#e8e6df', 'plastic#1d1f22', 'steel'
    extr(np.vstack([arc(.03, 0, 90, 6, .055, .075), arc(.03, 90, 180, 6, -.055, .075), arc(.05, 180, 270, 6, -.035, -.055), arc(.05, 270, 360, 6, .035, -.055)]), .032, m=w, plane='xy', b=.009); extr(np.vstack([arc(.03, 0, 90, 6, .057, .077), arc(.03, 90, 180, 6, -.057, .077), arc(.05, 180, 270, 6, -.037, -.057), arc(.05, 270, 360, 6, .037, -.057)]), .006, m='rubber', plane='xy', b=.002)
    extr(spline([(.045, .028), (.1, .028), (.104, .1), (.1, .2), (.075, .29), (.03, .345), (-.012, .352), (-.02, .328), (.012, .31), (.045, .265), (.06, .2), (.056, .1)], 5, True), .046, m=w, plane='yz', b=.01)
    # rotary light base, condenser and iris
    lathe([(.0, 0), (.034, 0), (.034, .014), (.028, .02), (.022, .022), (.021, .016), (0, .016)], (0, -.012, .032), d, 36, flute=(1, 0)); ball(.02, (0, -.012, .046), 'glow#fff6d8*1.5', s=(1, 1, .5), seg=24, rows=12); lathe([(.02, 0), (.026, .003), (.026, .018), (.018, .03), (0, .031)], (0, -.012, .098), st, 32); rod((.02, -.012, .108), (.045, -.03, .108), .0022, st); ball(.004, (.046, -.031, .108), d)
    # mechanical stage with rack, clips and stained slide
    box(.14, .13, .009, (0, -.01, .139), d, b=.002); box(.09, .05, .026, (0, .05, .115), d, b=.004); box(.13, .018, .009, (0, .032, .148), st, b=.0015); [box(.0009, .004, .0006, (-.055+i*.0055, .0245, .157), 'black', b=0) for i in range(21)]; cyl(.006, .05, (.062, .03, .1), d, seg=16); lathe([(.008, 0), (.0095, .002), (.0095, .014), (.008, .016)], (.062, .03, .092), d, 40, flute=(20, .05))
    box(.076, .0255, .0013, (0, -.018, .1482), 'glass#c8e4e8', b=0); box(.02, .02, .0004, (0, -.018, .1496), 'glass#f0f8fa', b=0); [blob(.0032, (.0035*math.cos(a), -.018+.0035*math.sin(a), .1503), 'gem#c03a78', (1, 1, .1), n=.3, sub=2) for a in (0, 2, 4.1)]; box(.018, .022, .0004, (-.027, -.018, .1496), 'paper#f0ece0', b=0)
    for s in sides():
        tube([(s*.05, .02, .149), (s*.045, .0, .1535), (s*.028, -.014, .1505)], .0016, st, 7, 4, flat=2.2); cyl(.005, .006, (s*.05, .022, .148), st, seg=16)
        for r, l, x in ((.0245, .016, .033), (.0135, .014, .049)):
            lathe([(0, -l/2), (r*.9, -l/2), (r, -l*.35), (r, l*.35), (r*.9, l/2), (0, l/2)], (s*x, .08, .15), d if r > .02 else st, 72, axis='x', flute=(30, .02)); cyl(r*.72, .001, (s*(x+l/2), .08, .15), st, axis='x', seg=26) if r > .02 else None
    # revolving nosepiece with banded objectives
    lathe([(0, 0), (.022, .003), (.031, .012), (.03, .022), (.02, .03), (.012, .034), (0, .034)], (0, -.012, .288), st, 40)
    for k, a in enumerate((-1.57, .3, 2.0, 3.6)):
        b0, b1 = np.array((.014*math.cos(a), -.012+.014*math.sin(a), .296)), np.array((.03*math.cos(a), -.012+.03*math.sin(a), .296-(.075, .055, .045, .064)[k]))
        if k == 0:
            b0, b1 = np.array((0, -.012, .3)), np.array((0, -.0155, .222))
        M = frame(b0, b1-b0, (0, 1, .1)); L_ = np.linalg.norm(b1-b0); S.stack.append(S.stack[-1] @ M); lathe([(0, 0), (.0115, 0), (.0115, L_*.25), (.0102, L_*.3), (.0102, L_*.7), (.0075, L_*.82), (.005, L_*.97), (.0025, L_), (0, L_)], m='chrome', seg=26, axis='x'); lathe([(.0104, L_*.45), (.0108, L_*.46), (.0108, L_*.53), (.0104, L_*.54)], m='gloss'+('#3f8fd0', '#e0c030', '#d03a30', '#f0f0f0')[k], seg=26, axis='x'); S.stack.pop()
    # head, prism housing and inclined binocular eyepieces
    lathe([(.026, 0), (.03, .004), (.03, .018), (.026, .022), (0, .022)], (0, -.005, .34), d, 36); hull([(x, y, z) for x in (-.034, .034) for y, z in ((-.045, .362), (.045, .362), (.05, .392), (-.01, .418), (-.05, .4))], w, soft=20)
    for s in sides():
        with at(s*.026, -.03, .398, (38, 0, 0)):
            lathe([(0, -.012), (.0155, -.012), (.0155, .042), (.014, .046), (.0135, .07), (.0165, .072), (.0175, .078), (.0175, .094), (.0165, .098), (.0125, .099), (.011, .094), (0, .093)], m=d, seg=32); torus(.0158, .001, (0, 0, .03), 'chrome', seg=32, seg2=6); lathe([(.0172, .092), (.0195, .1), (.0192, .108), (.0165, .1)], m='rubber', seg=30); ball(.0112, (0, 0, .0935), 'gem#5a7ab0', s=(1, 1, .25), seg=22, rows=9)
    box(.03, .001, .012, (0, -.108, .012), 'steel', b=0); tube([(.03, .1, .02), (.05, .13, .008), (.09, .14, .004), (.13, .12, .004)], .003, 'rubber', 8, 6)
    with at(.12, -.05, 0, (0, 0, 20)):
        box(.085, .034, .02, m='wood~.3#b98a58', b=.002); [box(.076, .0013, .026, (0, -.012+i*.006, .006), 'glass#c8e4e8', b=0) for i in range(5)]


@asset('home', 'chemistry-set-bubbling', LB+' puzzle-platformer', 'science flask beaker burner')
def _():
    st = 'steel'
    boards(.66, .3, 3, .02, m='wood~.6#6a4a34', wob=.0, gap=.0015); [box(.3, .035, .014, (0, s*.1, -.012), 'wood#4a3222') if False else None for s in sides()]
    G = lambda P, p, c='glass#d8ecee', s=36: lathe(P, p, c, s)
    # retort stand with clamp
    box(.13, .1, .012, (-.2, .075, .02), 'enamel#4a5258', b=.003); rod((-.2, .09, .03), (-.2, .09, .5), .0055, st, seg=16); ball(.0065, (-.2, .09, .5), st)
    for z in (.305, .172):
        box(.022, .022, .024, (-.2, .09, z), 'metal#5a6066', c=True, b=.004); rod((-.216, .09, z), (-.236, .09, z), .0032, st); extr(rrect(.004, .016, .0015, 3), .012, (-.24, .09, z-.006), st, 'xy'); rod((-.2, .09, z), (-.2, .008, z), .0042, st)
    torus(.0345, .003, (-.2, -.03, .172), st, seg=36, seg2=9); [tube([(-.2+.0185*s, .008, .305), (-.2+.022*s, -.02, .305), (-.2+.0145*s, -.05, .305)], .0035, st, 9, 4) for s in sides()]; box(.075, .075, .0012, (-.2, -.03, .175), 'steel#a8aaac', b=0); [rod((-.2-.037+i*.0074, -.067, .1765), (-.2-.037+i*.0074, .007, .1765), .0006, 'steel', seg=4) for i in range(11)]; [rod((-.237, -.067+i*.0074, .1768), (-.163, -.067+i*.0074, .1768), .0006, 'steel', seg=4) for i in range(11)]
    # boiling flask
    o = (-.2, -.03, .178); F_ = [(0, .002), (.025, .0), (.045, .012), (.056, .036), (.052, .062), (.034, .088), (.0165, .104), (.0135, .116), (.0135, .164), (.0165, .167), (.0165, .172), (.0125, .172), (.0115, .165)]
    G(F_, o); p = lathe([(0, .004), (.025, .003), (.043, .014), (.0535, .036), (.0525, .052), (.0525, .054), (0, .054)], o, 'liquid#3fd860', 34)
    for i in range(26):
        a, r = i*2.4, .046*math.sqrt(((i*.618) % 1)); ball(rand(.0022, .0062), (o[0]+r*math.cos(a), o[1]+r*math.sin(a), o[2]+(.054 if i % 2 else rand(.012, .048))), 'gem#a8f8b8', seg=12, rows=8)
    lathe([(0, 0), (.0125, 0), (.0145, .016), (.0145, .024), (0, .024)], (o[0], o[1], o[2]+.158), 'rubber#7a4a3a', 22)
    # burner with air collar, gas tap, hose and a double flame
    lathe([(0, 0), (.04, 0), (.041, .004), (.038, .009), (.02, .014), (.011, .02), (.011, .03), (.0075, .032), (.0075, .098), (.009, .1), (.009, .106), (.0062, .106), (.0062, .09), (0, .09)], (-.2, -.03, .02), 'brass', 34); lathe([(.0082, .034), (.0105, .035), (.0105, .052), (.0082, .053)], (-.2, -.03, .02), st, 40, flute=(18, .03)); rod((-.2, -.03, .042), (-.262, -.05, .042), .0042, 'brass'); tube([(-.262, -.05, .042), (-.3, -.07, .035), (-.33, -.1, .026), (-.31, -.14, .026)], .0062, 'rubber#b8603a', 10, 6)
    lathe([(.0055, 0), (.0095, .012), (.0085, .026), (.003, .044), (0, .046)], (-.2, -.03, .124), 'glow#4a90ff*1.1', 18, sm=2); lathe([(.003, 0), (.0045, .008), (.003, .018), (0, .026)], (-.2, -.03, .124), 'glow#c8f0ff*1.6', 14, sm=2)
    # delivery tube with a coil, leading into the conical flask
    q = [(-.2, -.03, .31), (-.2, -.03, .39), (-.18, -.03, .41), (-.14, -.03, .405)]+[(-.1+.0*t+.012*t/TAU*1.2-.02, -.03+.02*math.sin(t), .385+.02*math.cos(t)) for t in np.linspace(0, TAU*4, 34)]+[(-.02, -.03, .385), (0, -.03, .34), (0, -.03, .2), (0, -.03, .09)]
    tube(q, .0036, 'glass#d8ecee', 8, 2)
    o = (0, -.03, .02); G([(0, .003), (.05, 0), (.058, .004), (.058, .012), (.03, .068), (.0165, .096), (.0155, .13), (.0205, .133), (.0205, .138), (.0145, .138), (.0135, .13)], o); lathe([(0, .005), (.05, .003), (.0555, .006), (.0555, .012), (.0385, .046), (.0385, .048), (0, .048)], o, 'liquid#a04ae0', 34); [box(.012 if i % 2 else .02, .0006, .001, (0, o[1]-.054+.0125*i*.52*1.15, o[2]+.016+i*.0105), 'white', (-28, 0, 0), b=0) for i in range(5)]; lathe([(0, 0), (.0135, 0), (.0158, .014), (.0158, .02), (0, .02)], (0, -.03, .144), 'rubber#7a4a3a', 22)
    [ball(rand(.002, .004), (.02*math.cos(i*2.4)*((i*.6) % 1), -.03+.02*math.sin(i*2.4)*((i*.6) % 1), .03+i*.0035), 'gem#d8a8ff', seg=10, rows=7) for i in range(11)]
    # beaker with a spout, graduations and a stirring rod
    with at(.125, -.05, .02):
        p = lathe([(0, .002), (.034, 0), (.037, .003), (.037, .092), (.0395, .096), (.0385, .098), (.0355, .093), (.0355, .004), (0, .004)], m='glass#d8ecee', seg=48); k = np.exp(-((np.arctan2(p.V[:, 1]+.05, p.V[:, 0]-.125)+1.0)/.25)**2)*(p.V[:, 2] > .11); p.V[:, 0] += .005*k; p.V[:, 1] -= .007*k
        lathe([(0, .004), (.0345, .004), (.0348, .06), (.0335, .058), (0, .058)], m='liquid#f0803a', seg=36); [box(.014 if i % 2 else .022, .0005, .001, (0, -.0373, .02+i*.0115), 'white', b=0) for i in range(6)]; rod((-.014, .01, .008), (.03, -.012, .135), .0028, 'glass#e8f4f6', seg=12)
    # rack of tubes, mortar, and notes
    for z in (.03, .096):
        extr(rrect(.17, .044, .006, 4), .01, (.205, .085, z), 'wood~.3#c79a63', 'xy', b=.002)
    [box(.012, .047, .1, (.205+s*.0787, .085, .0195), 'wood~.3#b98a58', b=.002) for s in sides()]
    for i, c in enumerate(('#e04a4a', '#4a9ae0', '#f0d03a', '#4ae06a')):
        x = .151+i*.036; G([(0, 0), (.006, .002), (.0098, .009), (.0102, .02), (.0102, .114), (.0122, .117), (.0112, .119), (.0092, .114)], (x, .085, .037), s=22); lathe([(0, .001), (.0055, .003), (.0089, .0095), (.0092, .05+.012*i), (0, .05+.012*i)], (x, .085, .037), 'liquid'+c, 20)
    with at(.27, -.06, .02):
        lathe([(0, 0), (.02, 0), (.021, .004), (.017, .008), (.03, .02), (.036, .038), (.037, .046), (.034, .047), (.03, .036), (.02, .02), (0, .014)], m='ceramic', seg=40, sm=2); rod((0, .0, .02), (.03, .02, .075), .0055, 'ceramic', .0042, 14); ball(.0085, (0, 0, .024), 'ceramic', s=(1, 1, 1.1)); lathe([(0, 0), (.024, 0), (.015, .006), (0, .009)], (0, 0, .018), 'sand~.1#4a90c8', 20)
    with at(.02, .085, .0205, (0, 0, -9)):
        box(.13, .09, .001, m='paper#f4eedc', b=0); [box(rand(.05, .1), .001, .0006, (-.01, .034-.01*i, .001), 'black', b=0) for i in range(6)]; tube([(.03+.01*math.cos(a), -.02+.01*math.sin(a), .0014) for a in np.arange(6)*TAU/6], .0006, 'black', 4, 0, True); rod((-.05, -.03, .004), (.05, -.036, .004), .003, 'gloss#f0b820', seg=6)


@asset('home', 'skeleton-anatomy-model', LB+' '+SC, 'science bones classroom')
def _():
    B_ = '#e4d9bd'; bm = 'bone~.5#ffffff'
    cav = lambda V, N, T: T*np.clip(.9+.12*ripple(V, 40, 3), .6, 1.05)[:, None]
    for i in ring(5, 0, 18):
        tube([(0, 0, .07), (.12, 0, .075), (.27, 0, .05)], [.017, .014, .011], 'enamel#1c1e22', 12, 4); box(.02, .012, .03, (.27, 0, .03), 'steel', b=.003); cyl(.022, .016, (.27, 0, .022), 'rubber', axis='y', seg=20)
    cyl(.026, .06, (0, 0, .05), 'enamel#1c1e22'); tube([(0, 0, .06), (0, .0, .3), (0, .055, .6), (0, .06, .9)], .009, 'chrome', 12, 5)
    q = spline([(0, .035, .93), (0, .01, 1.05), (0, .04, 1.2), (0, .055, 1.34), (0, .03, 1.45), (0, .008, 1.53)], 5); q = np.array([q[int(i)] for i in np.linspace(0, len(q)-1, 24)])
    # vertebrae: body, disc, spinous and transverse processes
    for i, p in enumerate(q):
        r = .0225-.0005*i; t = q[min(i+1, 23)]-q[max(i-1, 0)]; a = math.degrees(math.atan2(-t[1], t[2]))
        with at(*p, rot=(a, 0, 0)):
            lathe([(0, -.0085), (r*.95, -.0085), (r*.8, 0), (r*.95, .0085), (0, .0085)], m=bm.replace('#ffffff', B_), seg=9); cyl(r*.88, .0055, (0, 0, .0085), 'rubber#c8b89a', seg=9); tube([(0, r*.7, 0), (0, r*1.9, -.008), (0, r*2.4, -.018)], [.0075, .005, .0035], 'bone~.5'+B_, 6, 2); tube([(-r*1.75, r*1.1, .002), (0, r*.8, 0), (r*1.75, r*1.1, .002)], [.0035, .006, .0035], 'bone~.5'+B_, 6, 2)
    # ribs sweep down and forward to cartilage on the breastbone
    for i in range(12):
        z = 1.435-i*.0285; R = (.062, .088, .104, .114, .12, .124, .126, .126, .122, .112, .098, .08)[i]; d = (.05, .074, .09, .1, .106, .11, .112, .11, .1, .085, .04, .0)[i]
        for s in sides():
            P = [(s*.012, .066, z), (s*R*.55, .098, z-.004), (s*R*.95, .06, z-.018), (s*R*1.02, .0, z-.036)]
            if i < 10:
                P += [(s*R*.84, -.06, z-.052), (s*R*.5, -d*.82, z-.058)]
            tube(P, .0058, 'bone~.5'+B_, 6, 3, flat=1.35)
            if i < 10:
                tube([P[-1], (s*R*.3, -d*1.0, z-.05+.012*max(0, i-4)), (s*.012, -.104, max(1.185, z-.035+.018*max(0, i-5)))], .0052, 'rubber#c8b89a', 7, 3)
    sculpt([B((0, -.098, 1.385), (.05, .016, .05), .008, B_), B((0, -.107, 1.29), (.032, .014, .15), .007, B_, .01), C((0, -.108, 1.205), (0, -.106, 1.175), .008, .003, B_, .01)], .01, 50, bm)
    # pelvis with flared wings, sockets and sacrum
    P = [C((0, .045, .99), (0, .055, .9), .034, .012, B_)]+mir(L([(.02, .045, .985), (.075, .05, 1.0), (.118, .0, .99), (.118, -.045, .965)], [.016, .017, .014, .012], B_, .012), E((.078, .025, .965), (.05, .013, .05), B_, .012, (0, 0, -32)), C((.09, .0, .94), (.09, .002, .915), .03, .028, B_, .02), C((.09, -.01, .925), (.014, -.05, .905), .013, .014, B_, .014), L([(.085, .02, .905), (.06, .03, .86), (.03, -.01, .855), (.012, -.05, .895)], [.014, .016, .011, .011], B_, .01), cut(E((.112, -.005, .925), (.021, .022, .022)), .004))
    sculpt(P, .015, 92, bm, paint=cav)
    for s in sides():
        tube([(s*.018, -.094, 1.412), (s*.07, -.092, 1.43), (s*.12, -.03, 1.44), (s*.17, .0, 1.455)], [.009, .0065, .0065, .009], 'bone~.5'+B_, 8, 3)
        sculpt([E((s*.1, .092, 1.36), (.042, .006, .062), B_, None, (0, s*-14, s*-20)), C((s*.07, .102, 1.4), (s*.17, .055, 1.452), .006, .009, B_, .008), C((s*.14, .07, 1.405), (s*.152, .03, 1.42), .012, .013, B_, .012)], .008, 48, bm)
        def long(a, b, r, h0, h1, e=.35):
            a, b = np.array(a, float), np.array(b, float); d = b-a; o = np.array((1., 0, 0)); return [L([a, a+d*.12, a+d*.5+[0, -.006, 0], a+d*.88, b], [r*1.5, r, r*.85, r, r*1.5], B_, .006)]+[E(a+o*k*h0*.55, (h0*.8, h0*.8, h0*.7), B_, .01) for k in (-1, 1)]+[E(b+o*k*h1*.55, (h1*.8, h1*.85, h1*.7), B_, .008) for k in (-1, 1)]
        sculpt([E((s*.178, .015, 1.425), (.021, .021, .021), B_)]+long((s*.19, .012, 1.42), (s*.212, .005, 1.13), .0105, .012, .018), .006, 84, bm)
        sculpt(long((s*.204, .008, 1.108), (s*.214, -.04, .87), .0068, .009, .008), .004, 70, bm); sculpt(long((s*.224, .0, 1.105), (s*.24, -.045, .87), .0066, .0085, .01), .004, 70, bm)
        sculpt([E((s*.114, -.004, .922), (.022, .022, .022), B_), C((s*.114, -.004, .922), (s*.15, .004, .89), .011, .013, B_, .008), E((s*.156, .006, .9), (.014, .018, .022), B_, .012)]+long((s*.15, .004, .88), (s*.098, 0, .5), .0135, .014, .025), .008, 104, bm)
        sculpt([E((s*.098, -.036, .497), (.021, .012, .023), B_)], .004, 24, bm); sculpt(long((s*.095, .0, .468), (s*.098, .018, .1), .0118, .023, .014), .008, 88, bm); sculpt(long((s*.128, .014, .455), (s*.124, .024, .092), .0062, .009, .01), .004, 80, bm)
        # wrist, palm and jointed fingers
        [ball(.0078, (s*(.206+.0135*i), -.05-.004*(i % 2), .852-.011*j), 'bone~.5'+B_, s=(.95, .8, .8), seg=9, rows=6) for i in range(4) for j in range(2)]
        for i in range(5):
            x0 = s*(.202+.0115*i); f = s*(i-2)*.0055; l = (.6, .95, 1.05, 1, .8)[i]; p = np.array((x0, -.054, .833)); v = np.array((f*1.1 if i else -s*.022, -.012, -.055*l)); segs = (1, .72, .45, .32) if i else (.8, .75, .55)
            for k, g in enumerate(segs):
                n = p+v*g*(1 if k == 0 else 1); tube([p, (p+n)/2, n], [.0052, .0034, .0046], 'bone~.5'+B_, 7, 2); p = n+v*.03; v = v+[0, -.006, 0]
        # foot: heel, arch bones and toes
        sculpt([E((s*.1, .062, .042), (.018, .03, .024), B_), E((s*.1, .018, .066), (.02, .025, .018), B_, .01), E((s*.104, -.012, .052), (.024, .018, .015), B_, .01), E((s*.106, -.036, .043), (.026, .014, .012), B_, .008)], .008, 52, bm)
        for i in range(5):
            p = np.array((s*(.084+.0115*i), -.044, .04-.003*i)); w_ = np.array((s*(i-1.5)*.004, -.062+.004*i, -.014)); r = .0068 if i == 0 else .0045
            for g, rr in ((1, 1), (.42, .85), (.28, .8)):
                n = p+w_*g; n[2] = max(n[2], .012); tube([p, (p+n)/2, n], [r*rr*1.2, r*rr*.8, r*rr*1.1], 'bone~.5'+B_, 8, 2); p = n+w_*.05
    # skull with brow, cheekbones, sockets, nose and a hinged jaw
    with at(0, -.02, 1.625, (0, 0, 0)):
        P = [E((0, .022, .045), (.07, .088, .07), B_), E((0, -.035, .03), (.058, .045, .05), B_, .02), B((0, -.058, -.02), (.062, .05, .05), .018, B_, .015)]+mir(C((.012, -.078, .032), (.045, -.066, .034), .0085, .007, B_, .008), L([(.034, -.07, -.006), (.054, -.05, -.008), (.064, -.018, -.004), (.066, .012, .0)], [.0085, .008, .0055, .006], B_, .006), cut(E((.028, -.084, .012), (.0185, .032, .0165), rot=(0, 0, -10)), .004), cut(E((.075, -.02, .012), (.018, .03, .024)), .008), cut(E((.006, -.092, -.018), (.0058, .022, .011), rot=(0, 14, 0)), .002))
        sculpt(P+[cut(B((0, -.02, -.06), (.2, .2, .03), .002), .004)], .015, 100, bm, paint=cav)
        with node('jaw', 0, -.0, -.02):
            sculpt([L([(-.052, .006, .012), (-.05, .0, -.022), (-.038, -.034, -.04), (0, -.074, -.046), (.038, -.034, -.04), (.05, 0, -.022), (.052, .006, .012)], [.008, .0095, .0095, .0115, .0095, .0095, .008], B_, sm=5), E((0, -.079, -.05), (.014, .009, .009), B_, .01)], .006, 62, bm)
            [lathe([(0, 0), (.0024, 0), (.0029, .006), (.0024, .0105), (0, .0112)], (.0355*math.sin(a), .0-.0755*math.cos(a)+.002, -.0365), 'ceramic#f0ead6', 10) for a in np.linspace(-1.12, 1.12, 14)]
        [lathe([(0, 0), (.0026, .0006), (.0032, .005), (.0026, .012), (0, .012)], (.0355*math.sin(a), .0-.0785*math.cos(a), -.055), 'ceramic#f0ead6', 10) for a in np.linspace(-1.12, 1.12, 14)]
        cyl(.004, .03, (0, .02, .114), 'chrome'); torus(.009, .0022, (0, .02, .152), 'chrome', axis='x', seg=18, seg2=7)


@asset('scifi', 'specimen-tank-alien', LB+' metroidvania', 'laboratory tube creature')
def _():
    gm, st = 'gunmetal', 'steel'
    lathe([(0, 0), (.6, 0), (.62, .03), (.62, .09), (.56, .13), (.56, .24), (.59, .27), (.59, .34), (.52, .38), (.49, .38), (.49, .36), (0, .36)], m=gm, seg=48); lathe([(0, 0), (.49, 0), (.5, .02), (.58, .04), (.59, .08), (.56, .12), (.56, .22), (.6, .26), (.6, .33), (.5, .4), (.3, .43), (0, .43)], (0, 0, 2.03), gm, 48)
    lathe([(.462, 0), (.468, 0), (.468, 1.68), (.462, 1.68)], (0, 0, .37), 'glass#a8e8d0', 64); lathe([(0, 0), (.458, 0), (.458, 1.5), (0, 1.5)], (0, 0, .385), 'glass#4ae0a0', 56)
    for z in (.4, 1.18, 2.0):
        torus(.485, .022, (0, 0, z), st, seg=64, seg2=10)
    for i in ring(6, .5, 30):
        rod((0, 0, .36), (0, 0, 2.06), .017, st, seg=14); [bolt((.012, 0, z), .02, 'x', st) for z in (.3, 2.12, 1.18)]; box(.05, .16, .1, (.045, 0, .13), gm, b=.012); [box(.012, .12, .008, (.07, 0, .15+k*.02), 'black', b=0) for k in range(4)]
    cyl(.42, .012, (0, 0, .378), 'glow#5affb0*1.3', seg=48); lathe([(.3, 0), (.42, 0), (.42, .012), (.3, .012)], (0, 0, 2.015), 'glow#5affb0*1.2', 48)
    c, c2 = '#7fae92', '#b8d0a8'
    P = [E((0, .03, 1.5), (.15, .175, .155), c), E((0, -.05, 1.38), (.085, .09, .085), c, .05), L([(0, .02, 1.34), (0, .06, 1.2), (0, .07, 1.05), (0, .02, .92), (0, -.06, .86)], [.045, .085, .1, .085, .05], c, .04), L([(0, -.02, .88), (0, .1, .74), (.05, .14, .6), (.12, .05, .53), (.06, -.05, .56)], [.05, .034, .024, .015, .006], c, .03, sm=6), E((0, -.02, 1.08), (.075, .06, .12), c2, .04)]
    P += mir(L([(.07, .03, 1.25), (.17, .0, 1.1), (.14, -.12, 1.0), (.07, -.17, 1.06)], [.032, .024, .019, .014], c, .025), L([(.055, .03, .92), (.15, -.1, .88), (.14, -.03, .7), (.12, -.1, .6)], [.05, .034, .024, .017], c, .03), cut(E((.075, -.125, 1.45), (.05, .035, .06), rot=(0, 22, 0)), .015), L([(.03, -.06, 1.6), (.09, -.04, 1.6), (.13, .02, 1.56)], [.014, .016, .012], c, .02))
    for s in sides():
        P += [L([(s*.07, -.17, 1.06), (s*(.07-.018*(k-1)), -.205, 1.075-.01*k), (s*(.06-.02*(k-1)), -.22, 1.05-.012*k)], [.009, .0075, .004], c, .008) for k in range(3)]+[L([(s*.12, -.1, .6), (s*(.12+.022*(k-1)), -.14, .575), (s*(.12+.03*(k-1)), -.155, .55)], [.012, .009, .004], c, .008) for k in range(3)]
    ve = lambda V, N, T: T*(np.clip(.9+.25*ripple(V, 9, 3), .6, 1.15)-.35*np.exp(-(ripple(V, 7, 6)/.05)**2)*(V[:, 2] > 1.42))[:, None]
    sculpt(P, .035, 108, 'skin~2#ffffff', relief=lambda V, N: .0035*np.exp(-(ripple(V, 7, 6)/.07)**2)*(V[:, 2] > 1.42)+.0018*np.sin(V[:, 2]*150)*np.exp(-((V[:, 2]-1.08)/.1)**2)*(V[:, 1] < 0), paint=ve)
    for s in sides():
        ball(.046, (s*.073, -.1, 1.45), 'gem#0c1012', s=(.85, .6, 1.12), rot=(0, s*-20, 0), seg=28, rows=18)
    tube([(-.025, -.137, 1.352), (0, -.142, 1.348), (.025, -.137, 1.352)], .003, 'skin#4a6a58', 6, 3)
    for k, (P, r) in enumerate((([(0, -.08, 1.0), (.1, -.2, 1.1), (.18, -.1, 1.5), (.1, .05, 1.9), (.05, .05, 2.05)], .012), ([(0, .16, 1.15), (-.1, .26, 1.4), (-.12, .2, 1.8), (-.06, .1, 2.05)], .016), ([(0, .19, 1.5), (.06, .28, 1.7), (.03, .15, 2.05)], .011))):
        tube(P, r, 'rubber#2a3034', 10, 6); [torus(r*1.15, r*.25, tuple(p), 'rubber#4a5258', seg=12, seg2=5) for p in ()]; cyl(r*1.7, .02, tuple(P[0]), st, c=True, seg=14)
    for i in range(38):
        a, r = i*2.4, .43*math.sqrt((i*.618) % 1); ball(rand(.005, .02), (r*math.cos(a), r*math.sin(a), rand(.45, 1.85)), 'gem#c8ffe8', seg=12, rows=8)
    # console with screen, keys and gauges; ribbed hoses to the floor
    with at(0, -.6, .1):
        hull([(x, y, z) for x in (-.2, .2) for y, z in ((.1, 0), (-.06, 0), (-.09, .1), (.02, .3), (.1, .3))], gm, soft=10)
        with at(0, -.037, .2, (-29, 0, 0)):
            box(.3, .012, .16, (0, 0, -.06), 'black', b=.004); box(.18, .008, .12, (-.045, -.004, -.04), 'screen#1a7a5a', b=0); tube([(-.125+.16*u, -.009, .02+.03*math.sin(u*40)*math.exp(-((u*3 % 1)-.5)**2*30)) for u in np.linspace(0, 1, 60)], .0014, 'glow#a8ffd8*1.8', 5, 0); [box(.026, .01, .018, (.075+.034*(i % 2), -.006, -.04+.03*(i//2)), ('glow#ffb040*1.2', 'plastic#5a6068', 'plastic#5a6068', 'glow#ff4a3a*1.2', 'plastic#5a6068', 'glow#5affb0*1.2', 'plastic#5a6068', 'plastic#5a6068')[i], b=.002) for i in range(8)]
    for s in sides():
        P = [(s*.5, .22, .2), (s*.68, .3, .16), (s*.82, .2, .05), (s*.95, .28, .045)]; tube(P, .034, 'rubber', 12, 6); q = spline(P, 9); [torus(.036, .007, tuple(p), 'rubber#2e3236', rot=(90, 0, math.degrees(math.atan2(d[1], d[0]))-90), seg=14, seg2=5) for p, d in zip(q[1::2], np.gradient(q, axis=0)[1::2])]; cyl(.05, .05, tuple(P[0]), st, axis='x')
    with at(0, -.6, 2.22):
        box(.34, .03, .12, m='paint#e0b030', b=.004); sign('BIO-07', .05, (0, -.018, .035), 'black', t=.006)


@asset('home', 'telescope-tripod-star', SC+' space-exploration', 'astronomy science')
def _():
    b, k = 'brass', 'wood~.6#9c6d3e'
    for i in ring(3, 0, 90):
        for s in sides():
            beam((.055, s*.026, .9), (.3, s*.02, .34), .013, .024, k, (0, 1, 0))
        beam((.2, 0, .57), (.43, 0, .04), .022, .024, k, (0, 1, 0)); [box(.03, .066, .03, (x, 0, z), b, (0, 24, 0), c=True, b=.004) for x, z in ((.21, .545), (.297, .35))]; lathe([(.007, 0), (.01, .004), (.01, .02), (.004, .024)], (.3, -.033, .35), b, 24, (90, 0, 0), flute=(10, .08)); lathe([(0, 0), (.012, .006), (.017, .03), (.017, .05), (0, .05)], (.441, 0, .012), 'rubber', 20, (0, -23, 0)); cyl(.012, .075, (.06, 0, .895), b, axis='y', seg=20)
        rod((.02, 0, .47), (.245, 0, .47), .0045, b); ball(.009, (.245, 0, .47), b)
    lathe([(0, -.01), (.055, -.01), (.058, 0), (.05, .008), (.02, .012), (0, .012)], (0, 0, .47), b, 36); lathe([(.05, 0), (.075, .005), (.075, .035), (.05, .045), (.032, .05), (.03, .09), (.036, .095), (.036, .11), (0, .11)], (0, 0, .885), b, 40)
    for s in sides():
        extr(spline([(-.028, 0), (.028, 0), (.022, .1), (.026, .13), (0, .155), (-.026, .13), (-.022, .1)], 4, True), .012, (s*.074, 0, 1.01), b, 'yz', b=.003); lathe([(.012, 0), (.019, .003), (.019, .014), (.012, .018), (0, .018)], (s*.08, 0, 1.14), b, 36, (0, s*90, 0), flute=(16, .06))
    box(.16, .05, .014, (0, 0, .998), b, b=.004)
    with node('tube', 0, 0, 1.14, (-32, 0, 0)):
        w = 'paint#e6e0d0'
        lathe([(.0535, -.52), (.055, -.515), (.055, .33), (.0535, .335), (0, .335)], m=w, seg=56, axis='y'); lathe([(.0535, -.66), (.0665, -.655), (.068, -.64), (.068, -.53), (.064, -.52), (.056, -.505), (.054, -.505)], m=b, seg=56, axis='y'); lathe([(.053, -.66), (.0645, -.65), (.06, -.6), (.052, -.56), (.052, -.5)], m='rubber', seg=48, axis='y'); lathe([(0, -.612), (.03, -.608), (.0605, -.598), (.0605, -.59), (0, -.59)], m='gem#2a4a8a', seg=44, axis='y')
        [lathe([(.055, y-.012), (.0585, y-.01), (.0585, y+.01), (.055, y+.012)], m=b, seg=56, axis='y') for y in (-.42, .27)]; [lathe([(.055, y-.018), (.062, y-.016), (.062, y+.016), (.055, y+.018)], m=b, seg=56, axis='y') for y in (-.05, .05)]; box(.05, .13, .02, (0, 0, -.074), b, b=.004)
        lathe([(.056, .325), (.057, .34), (.05, .365), (.033, .385), (.03, .39), (.03, .47), (.033, .474), (.033, .486), (.024, .49), (.022, .55), (.027, .556), (.027, .578), (.022, .584), (.018, .584), (0, .58)], m=b, seg=48, axis='y'); lathe([(.02, .555), (.0275, .56), (.03, .58), (.026, .59), (.016, .586), (0, .584)], m='ebony', seg=36, axis='y')
        for s in sides():
            cyl(.004, .03, (s*.045, .4, -.01), b, axis='x', seg=14); lathe([(.011, 0), (.0135, .002), (.0135, .012), (.011, .014), (0, .014)], (s*.057, .4, -.01), b, 36, (0, s*90, 0), flute=(16, .06))
        box(.008, .09, .003, (0, .43, -.03), b, b=0); [box(.009, .0015, .0014, (0, .39+i*.0035, -.0318), 'black', b=0) for i in range(24)]
        # finder scope in ring mounts
        [(tube([(0, y, .055), (0, y, .072)], .005, b, 10, 0), lathe([(.0165, y-.005), (.021, y-.005), (.021, y+.005), (.0165, y+.005)], (0, 0, .093), b, 28, axis='y'), [rod((.02*math.cos(a), y, .093+.02*math.sin(a)), (.028*math.cos(a), y, .093+.028*math.sin(a)), .0022, b) for a in (.5, 2.6, 4.7)]) for y in (.08, .2)]; lathe([(0, .02), (.0185, .02), (.0185, .06), (.0145, .07), (.0145, .23), (.011, .24), (.011, .27), (.014, .272), (.014, .285), (0, .285)], (0, 0, .093), 'enamel#1d1f22', 28, axis='y'); lathe([(0, .016), (.0165, .0195), (0, .0195)], (0, 0, .093), 'gem#2a4a8a', 24, axis='y')
        with at(0, -.15, .0555):
            box(.05, .03, .001, m=b, b=0); sign('LUNA', .011, (0, .004, .0012), 'black', (-90, 0, 0), t=.0006) if False else None
    [cyl(r, .009, (0, 0, .4815+.0), b, seg=24) for r in ()]; chain((0, 0, .885), (0, 0, .6), .03, .003, b); lathe([(0, 0), (.004, .004), (.018, .04), (.012, .06), (0, .066)], (0, 0, .535), b, 22, sm=2)


@asset('home', 'atom-model-display', LB+' '+SC, 'science physics desk')
def _():
    lathe([(0, 0), (.085, 0), (.088, .004), (.088, .012), (.08, .018), (.074, .019), (.07, .024), (.03, .028), (.016, .036), (.009, .05), (0, .05)], m='ebony', seg=56); torus(.0775, .0016, (0, 0, .0195), 'brass', seg=56, seg2=8)
    box(.045, .003, .014, (0, -.0885, .002), 'brass', (0, 0, 0), b=.0006) if False else None
    with at(0, -.05, .0275, (-68, 0, 0)):
        box(.046, .0016, .015, (0, 0, -.007), 'brass', b=.0005); sign('CARBON', .0062, (0, -.0014, -.0028), 'black', t=.0006)
    lathe([(.009, .05), (.005, .056), (.0045, .1), (.0065, .104), (.0065, .11), (.004, .114), (.0035, .17), (0, .17)], m='brass', seg=24)
    with node('atom', 0, 0, .235):
        # close-packed nucleus of six protons and six neutrons, each a lit, seamed bead
        pts = np.array([(math.sqrt(1-z*z)*math.cos(i*2.4), math.sqrt(1-z*z)*math.sin(i*2.4), z) for i, z in ((i, 1-2*(i+.5)/12) for i in range(12))])*.0285
        for i, p in enumerate(pts):
            c = ('gloss#c8281e', 'gloss#e4dfd2')[i % 2]; ball(.0168, tuple(p), c, seg=30, rows=19); d = p/np.linalg.norm(p); u = np.cross(d, (0, 0, 1) if abs(d[2]) < .9 else (1, 0, 0)); u /= np.linalg.norm(u); w = np.cross(d, u); o = p+d*.0166
            [rod(tuple(o-a*.005), tuple(o+a*.005), .001, 'gloss#f8f4ea' if i % 2 == 0 else 'gloss#5a6068', seg=6) for a in ((u, w) if i % 2 == 0 else ())]
            torus(.0055, .0008, tuple(o-d*.0009), 'gloss#5a6068', rot=(math.degrees(math.acos(d[2])), 0, math.degrees(math.atan2(d[0], -d[1]))), seg=18, seg2=5) if i % 2 else None
        ball(.02, m='gloss#c8281e', seg=16, rows=10)
        for i, c in enumerate(('#2f7fd0', '#3aa04a', '#e8a028')):
            with at(rot=(68, 0, i*60)):
                torus(.13, .0021, m='chrome', seg=96, seg2=10); torus(.0915, .0014, m='brass', seg=72, seg2=8) if i == 0 else None
                for s in sides():
                    a = .8+i*1.1+(0 if s > 0 else math.pi)
                    with at(.13*math.cos(a), .13*math.sin(a), 0, (0, 0, math.degrees(a)+90)):
                        ball(.0105, m='gloss'+c, seg=28, rows=18); lathe([(.003, -.0135), (.005, -.0125), (.0062, -.009), (0, -.009)], m='brass', seg=16, axis='x'); lathe([(.0062, .009), (.005, .0125), (.003, .0135), (0, .009)], m='brass', seg=16, axis='x') if False else None; box(.0085, .0013, .0019, (0, 0, .0101), 'gloss#f8f4ea', c=True, b=0)
        [rod((0, 0, -.03), (0, 0, -.068), .003, 'brass') for _ in (0,)]
    for i in range(3):
        a = i*TAU/3+.5; tube([(.0045*math.cos(a), .0045*math.sin(a), .108), (.03*math.cos(a), .03*math.sin(a), .118), (.055*math.cos(a), .055*math.sin(a), .13)], [.002, .0016, .0012], 'brass', 8, 5) if False else None


# ---- parties
PY = 'party-minigames life-sim one-tap-casual'


@asset('play', 'balloon-bunch-party', PY, 'birthday celebration')
def _():
    C_ = ('#e8304a', '#3f8fe0', '#f0c020', '#4ac060', '#f070b0', '#8a5ae0', '#f08a2a', '#30c0c0')
    spots = [(0, 0, 2.0)]+[(.27*math.cos(i*TAU/7), .27*math.sin(i*TAU/7), 1.72+.13*(i % 2)+.05*(i % 3)) for i in range(7)]
    for i, ((x, y, z), c) in enumerate(zip(spots, C_)):
        k = rand(.92, 1.08)
        with at(x, y, z, (-y*70, x*70, rand(0, 90) if i else -18), k):
            if i == 0:
                # foil star with a crimped seam
                q = spline(star(5, .21, .12), 5, True); V = lambda s, h: [(px*s, 0, pz*s) if False else (px*s, h, pz*s) for px, pz in q]
                rings = [[(px*s, h, pz*s) for px, pz in q] for s, h in ((.03, -.072), (.35, -.066), (.62, -.05), (.82, -.028), (.93, -.006), (1.0, -.001), (1.0, .001), (.93, .006), (.82, .028), (.62, .05), (.35, .066), (.03, .072))]
                p = loft(rings, 'gold', soft=70); tube([(0, 0, -.11), (0, 0, -.16)], [.012, .008], 'gold', 10, 0)
            else:
                p = lathe([(0, -.196), (.012, -.195), (.013, -.188), (.022, -.178), (.055, -.145), (.1, -.092), (.132, -.03), (.139, .025), (.124, .085), (.088, .13), (.045, .152), (0, .158)], m='gem'+c, seg=44, sm=3); h = p.V @ [0, 0, 1.]; h = (h-h.min())/np.ptp(h); shade(p, np.clip(.62+.6*h, 0, 1)[:, None])
                lathe([(.0125, -.19), (.0075, -.197), (.017, -.212), (.0185, -.215), (.006, -.206), (0, -.205)], m='gem'+c, seg=20, flute=(7, .06)); torus(.0095, .003, (0, 0, -.196), 'gem'+c, seg=18, seg2=8)
        zz = z-(.2 if i else .16)*k
        a = i*1.7
        q = [(x*.93, y*.93, zz), (x*.62+.03*math.sin(a), y*.62+.03*math.cos(a), 1.2), (x*.2-.02*math.sin(a), y*.2, .65), (0, 0, .2)]; tube(q, .0017, 'paper#f4f0e8', 5, 7)
        tube([(.006*math.cos(a), .006*math.sin(a), .19), (.04*math.cos(a), .04*math.sin(a), .15)]+[(.06*math.cos(a)+.012*math.cos(t), .06*math.sin(a)+.012*math.sin(t), .14-.004*t) for t in np.linspace(0, 20, 26)], .0018, 'gloss'+c, 5, 2, flat=2)
    # weighted gift box with foil bow
    box(.13, .13, .1, m='paper#e8b820', b=.003); [[ball(.0055, (x, s*.0655, z), 'paper#f8f4ea', s=(1, .15, 1), seg=10, rows=6), ball(.0055, (s*.0655, x, z), 'paper#f8f4ea', s=(.15, 1, 1), seg=10, rows=6)] for s in sides() for x in (-.045, -.024, .024, .045) for z in (.02, .045, .07)]; box(.137, .137, .024, (0, 0, .082), 'paper#e8b820', b=.003); [box(*((.139, .026, .107) if k else (.026, .139, .1072)), m='gloss#d8283e', b=.0006) for k in range(2)]; bow(.17, 'gloss#d8283e', (0, 0, .106), (0, 0, 25), loops=3)


@asset('play', 'pinata-donkey', PY, 'fiesta candy party')
def _():
    C_ = ('#e8304a', '#f0a020', '#f4d030', '#4ac060', '#3f9ae0', '#8a5ad8', '#f070b0')
    cord([(0, 0, 1.62), (0, .004, 1.4), (0, 0, 1.16)], .0085); torus(.028, .006, (0, 0, 1.0), 'steel', axis='x', seg=22, seg2=8); [cord([(0, 0, 1.16), (0, q*.05, 1.08), (0, 0, 1.022)], .007) for q in sides()]
    def fringe(P, r, n, k0=0, m0=30):
        """Rows of cut tissue paper round a limb: every strip flares and curls at its end."""
        P = np.array(P, float); t = np.linspace(0, 1, len(P)); rr = np.array(r, float)
        g = lambda u: (np.array([np.interp(u, t, P[:, j]) for j in range(3)]), np.interp(u, np.linspace(0, 1, len(rr)), rr))
        tube(P, list(rr*.93), 'paper#c8a070', 14, 3)
        for i in range(n):
            u0, u1 = i/n, min(1.0, (i+1.55)/n); a, ra = g(u0); b, rb = g(u1); d = P[-1]-P[0] if len(P) == 2 else g(min(1, u0+.05))[0]-g(max(0, u0-.05))[0]; d = d/np.linalg.norm(d); u = np.cross(d, (1, 0, 0)) if abs(d[0]) < .9 else np.cross(d, (0, 1, 0)); u /= np.linalg.norm(u); w = np.cross(d, u)
            m = max(12, int(m0*max(rr)/.16)); V, F, T = [], [], []; col = lin(C_[(i+k0) % 7])
            for j in range(m):
                for e, (c, rad, sh) in enumerate(((a, ra*.98, .75), (a+(b-a)*.6, (ra+rb)*.53, 1), (b, rb*1.17+rand(-.004, .006), .9))):
                    for q in ((j+.04)/m, (j+.96)/m):
                        z = q*TAU+(.03*(e == 2)*math.sin(j*3.1)); V.append(c+(u*math.cos(z)+w*math.sin(z))*rad); T.append(col*sh*(.86+.14*((j*7) % 5)/4))
                o = j*6; F += [(o, o+1, o+3), (o, o+3, o+2), (o+2, o+3, o+5), (o+2, o+5, o+4)]
            emit(np.array(V), F, 'leaf#ffffff', soft=40, tint=np.array(T))
    fringe([(0, .33, .79), (0, 0, .81), (0, -.33, .83)], [.13, .172, .15], 10, 0, 34); fringe([(0, -.25, .86), (0, -.36, 1.0), (0, -.43, 1.14)], [.115, .095, .09], 5, 3, 26); fringe([(0, -.36, 1.16), (0, -.5, 1.1), (0, -.68, 1.02)], [.105, .09, .062], 6, 1, 26); ball(.066, (0, -.685, 1.015), 'paper#f070b0', s=(1, .5, 1), seg=20, rows=12); ball(.125, (0, .31, .79), 'paper#e8304a', s=(1, .6, 1), seg=20, rows=12)
    ball(.152, (0, -.32, .83), 'paper#8a5ad8', s=(1, .45, 1), seg=24, rows=12)
    for x in sides():
        [fringe([(x*.09, y, .72), (x*.1, y, .33)], [.066, .052], 7, 2+(y > 0), 26) for y in (-.2, .22)]; [cyl(.053, .012, (x*.1, y, .318), 'paper#8a5ad8', seg=22) for y in (-.2, .22)]
        with at(x*.052, -.35, 1.23, (14, x*14, 0)):
            sheet(lambda u, v: ((v-.5)*.075*math.sin(math.pi*(.18+.82*(1-u))), -.02*math.sin(math.pi*v), .19*u), 9, 6, 'paper#f070b0', .006); sheet(lambda u, v: ((v-.5)*.045*math.sin(math.pi*(.18+.82*(1-u))), -.008-.014*math.sin(math.pi*v), .02+.14*u), 7, 4, 'paper#f8d0e0', .003)
        ball(.026, (x*.084, -.5, 1.135), 'paper#fbf8f0', s=(.4, 1, 1), seg=20, rows=13); ball(.0145, (x*.0945, -.505, 1.135), 'gloss#15100d', s=(.35, 1, 1), seg=16, rows=10); [tube([(x*.088, -.5+q*.012, 1.158), (x*.108, -.5+q*.022, 1.176)], [.0025, .0008], 'black', 5, 0) for q in (-1, 0, 1)]; ball(.009, (x*.024, -.719, 1.03), 'black', s=(1, .3, 1), seg=12, rows=8)
    [[feather(.085, .02, M=frame((0, -.27-.022*i, .96+.036*i), (s*.55, .35, .9), (0, 1, 0)), c=(C_[i % 7], C_[i % 7]), seed=i, n=3) for s in (-1, 0, 1)] for i in range(9)]
    tube([(0, .36, .85), (0, .45, .84), (0, .49, .74)], [.02, .016, .014], 'paper#e8304a', 10); [tube([(0, .488, .76), (.03*math.cos(a), .49+.03*math.sin(a), .66), (.045*math.cos(a), .49+.045*math.sin(a), .55)], [.006, .006, .002], 'leaf'+C_[i % 7], 4, 2, flat=.3) for i, a in enumerate(np.arange(14)*TAU/14)]
    # wrapped sweets spilling from the belly
    for i in range(16):
        a, r = i*2.4, .33*math.sqrt((i+.5)/16)
        with at(r*math.cos(a), r*math.sin(a), .0155, (0, rand(-10, 10), i*50)):
            c = C_[i % 7]; ball(.0155, m='gloss'+c, s=(1.35, 1, 1), seg=16, rows=10); torus(.0135, .003, m='gloss#f8f4ea', axis='x', seg=16, seg2=6); [lathe([(.004, 0), (.015, .02), (.0145, .021), (.003, .002)], (s*.018, 0, 0), 'gem'+c, 14, (0, s*90, 0), flute=(5, .2)) for s in sides()]


@asset('play', 'gift-boxes-stacked', PY+' idle-and-incremental', 'present birthday christmas')
def _():
    for n, (x, y, z, w, h, a, c, r, pat) in enumerate(((-.02, 0, 0, .42, .3, 8, '#b8242e', '#e8c040', 'dots'), (.0, .01, .32, .32, .22, -14, '#2f74b8', '#f0eee6', 'stripes'), (.0, 0, .56, .2, .16, 20, '#3a9a50', '#d8283e', 'stars'), (.42, -.12, 0, .24, .24, 35, '#7a4ac0', '#f0a0d0', 'dots'))):
        pc = ('#e86a60', '#8ac0ec', '#a8e0a0', '#b898ec')[n]
        with at(x, y, z, (0, 0, a)):
            box(w, w, h*.84, m='paper~.25'+c, b=.0025); box(w*1.05, w*1.05, h*.2, (0, 0, h*.8), 'paper~.25'+c, b=.0035); box(w*1.035, w*1.035, .002, (0, 0, h*.798), 'black', b=0)
            # printed wrap on all four walls and the lid
            for q in range(4):
                with at(rot=(0, 0, q*90)):
                    if pat == 'stripes':
                        [box(w*.028, .0012, h*.77, (-w/2+w*(i+.5)/10, -w/2-.0002, .008), 'paper~.25'+pc, b=0) for i in range(10)]
                    else:
                        for i in range(6):
                            for j in range(3):
                                px, pz = -w/2+w*(i+.5+.5*(j % 2)-.25)/6, h*(.13+.25*j)
                                if abs(px) > w*.085 and abs(px) < w*.47:
                                    extr(circ(w*.02, 14) if pat == 'dots' else star(5, w*.032, w*.013), .0014, (px, -w/2, pz), 'paper~.25'+pc, b=0)
            [box(w*1.056 if k else w*.13, w*.13 if k else w*1.056, h*1.004+.003*k-.003, (0, 0, .003), 'cloth~.3'+r, b=.001) for k in range(2)]; [box(w*1.0575 if k else w*.012, w*.012 if k else w*1.0575, h*1.004+.0014+.003*k-.005, (0 if k else s*w*.055, s*w*.055 if k else 0, .005), 'gold', b=0) for k in range(2) for s in sides()]
            bow(w*.95, 'cloth~.3'+r, (0, 0, h*1.007), (0, 0, 22), loops=2 if n % 2 else 3)
            if n in (0, 3):
                with at(w*.3, -w*.38, h*1.004, (0, 0, -20)):
                    extr([(-.03, -.02), (.02, -.02), (.034, 0), (.02, .02), (-.03, .02)], .0015, m='paper#f4eedc', plane='xy', b=0); torus(.004, .001, (.024, 0, .0016), 'brass', seg=12, seg2=5); [box(.03, .0012, .0005, (-.006, .009-.009*i, .0015), 'black', b=0) for i in range(3)]; tube([(.024, 0, .002), (.05, .03, .004), (.06, .07, .004)], .001, 'gold', 5, 5)
    for k, (c, x, y) in enumerate((('#d8283e', .25, -.33), ('#e8c040', -.1, -.36), ('#4a9ae0', .12, -.4))):
        tube([(x+.02*t/6*3+.0, y+.018*math.cos(t), .02+.018*math.sin(t)) for t in np.linspace(0, 26, 60)], .0045, 'gloss'+c, 4, 0, flat=.2)


@asset('play', 'party-table-snacks', PY+' cooking-and-time-management', 'birthday food drink')
def _():
    for x in sides():
        for y in sides():
            lathe([(0, 0), (.02, 0), (.022, .02), (.016, .05), (.02, .2), (.026, .45), (.018, .48), (.03, .5), (.03, .72), (0, .72)], (x*.76, y*.33, 0), 'white', 20)
    box(1.66, .78, .035, (0, 0, .715), 'white', b=.008)
    def cl(u, v):
        a = u*TAU; q = lambda c: math.copysign(abs(c)**.2, c); f = .02*math.sin(a*22)+.012*math.sin(a*9+1); cor = (abs(math.sin(2*a))**6)
        return (.862+.03*v+f*v)*q(math.cos(a)), (.42+.03*v+f*v)*q(math.sin(a)), .758-.29*v-.05*cor*v+.018*math.cos(a*30)*(v > .99)
    p = sheet(cl, 90, 4, 'cloth~.4#e88aa8', .004); extr(rrect(1.722, .838, .05, 6), .008, (0, 0, .7505), 'cloth~.4#e88aa8', 'xy', b=.003); tube([cl(i/130, 1) for i in range(130)], .005, 'cloth~.4#fbf4ec', 5, 0, True); shade(p, np.clip(.75+.3*ripple(p.V, 24, 3, (1, 1, .1)), .5, 1)[:, None])
    B_ = lambda x, k: (x, -.458+.0*k, .735-.045*math.sin(math.pi*((x+.8) % .4)/.4))   # paper bunting swagged along the front
    tube([B_(x, 0) for x in np.linspace(-.8, .8, 49)], .003, 'cloth~.4#fbf4ec', 5, 0)
    for i in range(20):
        x = -.76+i*.08; p_ = B_(x, 0); extr([(-.032, 0), (.032, 0), (0, -.075)], .0022, (x, p_[1]-.003, p_[2]), 'gloss'+('#f0c030', '#3f9ae0', '#fbf4ec', '#4ab870', '#8a5ad0')[i % 5], b=0, rot=(-4, 0, 0))
    z = .7585
    # layered birthday cake with piping, drips, sprinkles, berries and a lifted slice
    with at(0, .06, z):
        lathe([(0, 0), (.06, 0), (.05, .01), (.016, .02), (.016, .05), (.05, .062), (.17, .066), (.178, .072), (.17, .074), (0, .074)], m='ceramic', seg=52)
        for k, (r, h, z0, c) in enumerate(((.145, .085, .074, '#fbf0dc'), (.1, .07, .159, '#f8c8d4'))):
            lathe([(0, 0), (r, 0), (r+.001, h*.3), (r-.001, h*.6), (r, h-.012), (r-.012, h), (0, h)], (0, 0, z0), 'gloss'+c, 52); n = int(r*130)
            p = lathe([(r-.03, h-.002), (r-.008, h+.004), (r+.004, h-.004), (r+.005, h-.018), (r-.001, h-.022)], (0, 0, z0), 'gloss#6a3420' if k == 0 else 'gloss#fbf4e8', 60)
            for i in range(n):
                a = i*TAU/n; [lathe([(0, 0), (.0115, .001), (.0125, .006), (.007, .013), (0, .02)], ((r+.006 if q == 0 else r-.014)*math.cos(a+q*.1), (r+.006 if q == 0 else r-.014)*math.sin(a+q*.1), z0+(0 if q == 0 else h+.002)), 'gloss'+('#e86a8a' if q == 0 else '#fbf8f0'), 9, (0, 0, i*20), flute=(5, .16)) for q in (0, 1)]
                if k == 0:
                    l = rand(.012, .04); tube([((r+.004)*math.cos(a+.05), (r+.004)*math.sin(a+.05), z0+h-.014), ((r+.004)*math.cos(a+.05), (r+.004)*math.sin(a+.05), z0+h-.014-l)], [.0055, .0062], 'gloss#6a3420', 8, 0)
        [rod(((.1005)*math.cos(i*2.4), .1005*math.sin(i*2.4), .172+.045*((i*.618) % 1)), ((.1005)*math.cos(i*2.4+.05), .1005*math.sin(i*2.4+.05), .172+.045*((i*.618) % 1)+.004), .0012, 'gloss'+('#3f9ae0', '#f0c020', '#4ac060', '#e8304a')[i % 4], seg=5) for i in range(22)]
        for i in range(6):
            a = i*TAU/6; x, y = .062*math.cos(a), .062*math.sin(a); c = ('#3f9ae0', '#f0c020', '#e8304a')[i % 3]
            lathe([(0, 0), (.0042, 0), (.0042, .058), (.003, .06), (0, .0595)], (x, y, .229), 'wax#f8f4ec', 14); tube([(x+.0044*math.cos(t), y+.0044*math.sin(t), .231+.0045*t) for t in np.linspace(0, 12, 20)], .0011, 'wax'+c, 5, 0); rod((x, y, .288), (x+.001, y, .294), .0006, 'black', seg=5); lathe([(0, 0), (.0035, .004), (.0042, .009), (.002, .018), (0, .022)], (x+.001, y, .291), 'glow#ffc850*1.8', 12, sm=2)
    # crisps and pretzels in glazed bowls, cupcakes, cups with straws, plates, cutlery and streamers
    for x, c in ((-.48, 'crisp'), (.5, 'pretz')):
        with at(x, .14, z):
            lathe([(0, 0), (.055, 0), (.057, .006), (.1, .035), (.122, .068), (.119, .07), (.095, .04), (.05, .011), (0, .01)], m='ceramic#3f8fd0', seg=48, sm=2); torus(.1205, .0025, (0, 0, .069), 'ceramic#f4f0e6', seg=52, seg2=7)
            for i in range(26 if c == 'crisp' else 14):
                a, r = i*2.4, .088*math.sqrt((i+.5)/30 if c == 'crisp' else (i+.5)/14); h = .045+.028*(1-r/.1)+.004*(i % 4)
                with at(r*math.cos(a), r*math.sin(a), h, (rand(-40, 40), rand(-40, 40), rand(0, 180))):
                    if c == 'crisp':
                        sheet(lambda u, v: ((.026*v)*math.cos(u*TAU), .02*v*math.sin(u*TAU), .009*v*v*math.cos(2*u*TAU)), 9, 2, 'food'+pick('#e8b850', '#f0c860', '#dca840'), .0012)
                    else:
                        tube([(-.016, -.016, 0), (.012, .004, .003), (.024, .014, 0), (.012, .025, 0), (0, .014, 0), (-.012, .025, 0), (-.024, .014, 0), (-.012, .004, -.003), (.016, -.016, 0)], .0042, 'food#9a5426', 6, 2)
    for i in range(5):
        x, y = -.2+.1*i+(.0 if i < 2 else .0), -.2-.05*(i % 2)
        with at(x, y, z):
            lathe([(0, 0), (.02, 0), (.029, .03), (.0275, .03), (0, .026)], m='paper'+('#f0c020', '#4ac060', '#3f9ae0')[i % 3], seg=26, flute=(13, .05)); q = [((.024-.0027*t)*math.cos(t*2.2), (.024-.0027*t)*math.sin(t*2.2), .033+.0042*t) for t in np.linspace(0, 8.6, 30)]; tube(q, list(np.linspace(.0085, .002, 30)), 'gloss'+('#f8c8d4', '#6a3420', '#fbf4e8')[i % 3], 7, 0); ball(.0062, (0, 0, .074), 'gloss#c8202a', seg=16, rows=10)
    for i in range(6):
        x, y, c = (-.7, -.52, -.36, .38, .54, .7)[i], -.24, ('#e8304a', '#f0c020', '#4ac060')[i % 3]
        with at(x, y+.03*(i % 2), z):
            lathe([(0, 0), (.026, 0), (.027, .003), (.035, .088), (.037, .09), (.0355, .092), (.0335, .088), (.0255, .005), (0, .005)], m='gloss'+c, seg=22); [torus(.0285+.0016*k, .0008, (0, 0, .02+.014*k), 'gloss'+c, seg=22, seg2=4) for k in range(2)]; cyl(.0325, .003, (0, 0, .072), 'liquid#f0902a', seg=26); tube([(-.012, 0, .01), (.012, 0, .105), (.018, 0, .118), (.04, 0, .128)], .0032, 'gloss#fbf8f0', 9, 4); tube([(-.012+.024*t/20+.0035*math.cos(t), .0035*math.sin(t), .01+.095*t/20) for t in np.linspace(12, 20, 18)], .0011, 'gloss'+c, 5, 0)
    for s in sides():
        with at(s*.72, .1, z):
            lathe([(0, 0), (.07, 0), (.1, .012), (.099, .014), (.068, .004), (0, .004)], m='ceramic#fbf4ec', seg=48); torus(.088, .0014, (0, 0, .0095), 'gloss#e86a8a', seg=48, seg2=6)
    [tube([(x+.03*math.cos(t*2+x), -.02+.13*math.sin(x*9)+.0*t, z+.004+.012*abs(math.sin(t*3))) if False else (x-.25+.5*t/6, .33+.02*math.sin(t*3+x), z+.006+.006*math.sin(t*6)) for t in np.linspace(0, 6, 34)], .005, 'gloss'+c, 4, 0, flat=.15) for x, c in ((-.35, '#e8304a'), (.35, '#3f9ae0'))]
    [box(.009, .007, .0006, (rand(-.8, .8), rand(-.38, .38), z+.0004), 'gloss'+('#e8304a', '#f0c020', '#4ac060', '#3f9ae0', '#8a5ad8')[i % 5], (0, 0, rand(0, 90)), b=0) for i in range(44)]


@asset('play', 'disco-ball-stand', PY+' tap-rhythm rhythm-action', 'dance party mirror light')
def _():
    d = 'metal#26282c'
    for i in ring(3, 0, 30):
        tube([(0, 0, .24), (.12, 0, .13), (.36, 0, .02)], [.014, .014, .013], d, 12, 4); lathe([(0, 0), (.022, 0), (.024, .01), (.018, .03), (0, .03)], (.36, 0, 0), 'rubber', 20)
    lathe([(0, .1), (.028, .1), (.03, .12), (.03, .22), (.022, .24), (.018, .25), (.018, 1.1), (.0, 1.1)], m=d, seg=28); lathe([(0, 1.06), (.024, 1.06), (.026, 1.07), (.026, 1.13), (.014, 1.145), (.0125, 1.15), (0, 1.15)], m='enamel#3a3e44', seg=28); [lathe([(.007, 0), (.018, .004), (.018, .016), (.007, .02)], (.022, 0, z), d, 30, (0, 90, 0), flute=(8, .12)) for z in (1.1, .17)]
    tube([(0, 0, 1.1), (0, 0, 1.95), (0, -.03, 2.06), (0, -.14, 2.12), (0, -.44, 2.12)], .0125, 'chrome', 14, 6); ball(.017, (0, -.445, 2.12), d); beam((0, -.02, 1.86), (0, -.2, 2.1), .012, .012, d)
    with at(0, -.4, 1.92):
        lathe([(0, 0), (.036, 0), (.042, .006), (.042, .085), (.036, .092), (0, .092)], m=d, seg=32); [box(.004, .001, .05, (.042*math.cos(a), .042*math.sin(a), .02), 'black', (0, 0, math.degrees(a)+90), b=0) for a in np.arange(12)*TAU/12]; tube([(0, 0, .09), (0, 0, .195)], .005, 'steel', 8, 0); torus(.018, .004, (0, 0, .2), 'steel', axis='y', seg=20, seg2=8); rod((0, 0, 0), (0, 0, -.03), .005, 'steel')
        tube([(.03, .03, .08), (.04, .1, .13), (.018, .3, .19), (.016, .39, .02), (.018, .402, -.5)], .0035, 'rubber', 7, 5)
    with node('ball', 0, -.4, 1.62):
        R = .24
        ball(R*.972, m='gunmetal', seg=40, rows=26); lathe([(0, 0), (.036, 0), (.034, .012), (.012, .02), (0, .02)], (0, 0, R*.985), 'chrome', 28)
        V, F, T = [], [], []; g = np.random.default_rng(3); rows = 24
        for j in range(rows):
            e = -math.pi/2+math.pi*(j+.5)/rows; n = max(5, int(TAU*math.cos(e)/(math.pi/rows)))
            for i in range(n):
                # each mirror is tilted a hair, so reflections break up
                a = (i+.5*(j % 2))*TAU/n; o = np.array([math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e)]); u = np.array([-math.sin(a), math.cos(a), 0.]); w = np.cross(o, u); t = g.normal(0, .035, 2); q = o+u*t[0]+w*t[1]; q /= np.linalg.norm(q); u = u-q*(u @ q); u /= np.linalg.norm(u); w = np.cross(q, u); h = R*math.pi/rows*.47; hw = R*math.cos(e)*math.pi/n*.94; k = len(V)
                V += [o*R*.975+u*x*hw+w*y*h for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]+[o*R+u*x*hw*.93+w*y*h*.93 for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]; T += [np.full(3, g.uniform(.72, 1))]*8
                F += [(k+4, k+5, k+6), (k+4, k+6, k+7)]+[x for m in range(4) for x in ((k+m, k+(m+1) % 4, k+4+(m+1) % 4), (k+m, k+4+(m+1) % 4, k+4+m))]
        emit(np.array(V), F, 'chrome#f0f2f4', soft=5, tint=np.array(T))
    for k, (x, c) in enumerate(((-.5, '#ff3a8a'), (.5, '#3a9aff'))):
        with at(x, .0, 0, (0, 0, -x*50)):
            box(.2, .13, .016, m=d, b=.004); [extr(spline([(-.022, 0), (.022, 0), (.016, .17), (0, .19), (-.016, .17)], 3, True), .006, (s*.105, 0, .008), d, 'yz', b=.001) for s in sides()]; [lathe([(.006, 0), (.017, .003), (.017, .014), (.006, .018), (0, .018)], (s*.108, 0, .165), 'rubber', 30, (0, s*90, 0), flute=(8, .1)) for s in sides()]
            with node(f'light_{k+1}', 0, 0, .165, (35, 0, 0)):
                lathe([(0, .11), (.05, .108), (.066, .09), (.07, .07), (.07, -.08), (.082, -.085), (.082, -.115), (.074, -.115), (.074, -.09), (0, -.09)], m=d, seg=40, axis='y'); [torus(.071, .0035, (0, .02+.014*i, 0), d, axis='y', seg=36, seg2=6) for i in range(5)]; cyl(.073, .004, (0, -.094, 0), 'glow'+c+'*1.6', axis='y', seg=36); [ball(.0085, (r*math.cos(a), -.098, r*math.sin(a)), 'glow#ffffff*1.5', s=(1, .6, 1), seg=12, rows=7) for r, n in ((.0, 1), (.026, 6), (.053, 12)) for a in np.arange(n)*TAU/n]
                [box(.05, .003, .075, (0, -.13, s*.095-.0375), d, (s*-24, 0, 0), b=0) for s in sides()]
        tube([(x, .07, .02), (x*.8, .16, .005), (x*.4, .1, .005), (x*.1, .05, .01)], .004, 'rubber', 7, 6)


@asset('play', 'fireworks-rocket-set', PY, 'new year celebration')
def _():
    w = 'wood~.5#c79a63'
    boards(.62, .18, 2, .02, m=w, gap=.004, nails=None); [box(.03, .2, .03, (s*.24, 0, -.022), 'wood~.5#a87c4a', b=.003) for s in sides()]
    for s in sides():
        box(.024, .15, .32, (s*.295, 0, .02), w, b=.003); [ball(.004, (s*.308, y, z), 'steel', s=(.5, 1, 1), seg=8, rows=5) for y in (-.05, .05) for z in (.05, .3)]
    boards(.614, .14, 1, .018, (0, 0, .3), w); box(.614, .016, .06, (0, -.075, .1), w, b=.003); sign('DANGER', .032, (0, -.0835, .114), 'paint#b8281e', t=.0015, serif=True)
    for i, (c, d, h, tip) in enumerate((('#c8242e', '#f0d040', .5, 'cone'), ('#2f5ab8', '#f0eee6', .63, 'cone'), ('#3a9a50', '#f070b0', .52, 'round'), ('#e87a20', '#7a4ac8', .6, 'cone'))):
        x = -.205+i*.137
        with at(x, .0, .02, (-3, (i-1.5)*1.2, 25*i)):
            torus(.012, .003, (0, 0, .301), 'steel', seg=16, seg2=6); box(.0085, .0085, h+.02, (0, .038, 0), 'pine', b=.0015); z = h-.2
            lathe([(0, 0), (.0335, 0), (.0342, .002), (.0342, .238), (.0335, .24), (0, .24)], (0, 0, z), 'paper~.25'+c, 40)
            for k in range(7):
                sheet(lambda u, v, k=k: ((.0347)*math.cos(u*TAU), .0347*math.sin(u*TAU), z+.012+k*.034+.034*u*.9+.011*v), 34, 1, 'paper~.25'+d, .0004) if i % 2 == 0 else ([extr(star(5, .0085, .0036), .0016, (.0346*math.cos(a), .0346*math.sin(a), z+.03+k*.034), 'paper~.25'+d, rot=(0, 0, math.degrees(a)+90), b=0) for a in np.arange(8)*TAU/8+k*.39] if k < 6 else None)
            [lathe([(.0343, 0), (.0357, .001), (.0357, .009), (.0343, .01)], (0, 0, q), 'gold', 40) for q in (z, z+.23)]
            if tip == 'cone':
                lathe([(.0345, 0), (.047, -.002), (.0475, .002), (.02, .062), (.003, .105), (0, .108)], (0, 0, z+.24), 'paper~.25'+d, 40); ball(.006, (0, 0, z+.349), 'gold', seg=14, rows=9); [tube([(0, 0, z+.35), (.025*math.cos(a), .025*math.sin(a), z+.375), (.045*math.cos(a), .045*math.sin(a), z+.35)], [.0014, .0004], 'gold', 4, 3) for a in np.arange(7)*TAU/7]
            else:
                ball(.0345, (0, 0, z+.24), 'paper~.25'+d, seg=36, rows=20, lo=0); [tube([(.0348*math.cos(a)*math.cos(e), .0348*math.sin(a)*math.cos(e), z+.24+.0348*math.sin(e)) for e in np.linspace(0, 1.5, 7)], .0012, 'gold', 5, 0) for a in np.arange(8)*TAU/8]
            for a in (0, 120, 240) if i != 2 else ():
                with at(rot=(0, 0, a-90)):
                    extr([(.034, z), (.062, z-.03), (.062, z+.015), (.034, z+.075)], .003, m='paper~.25'+d, b=.0008)
            cyl(.026, .012, (0, 0, z-.012), 'paper#3a3430', seg=26); lathe([(.0, 0), (.0135, 0), (.018, -.014), (.015, -.014), (.01, -.002)], (0, 0, z-.01), 'steel', 24); cord([(0, 0, z-.012), (.014, -.02, z-.045), (.004, -.034, z-.075), (.016, -.04, z-.1)], .0018, 'cloth~.2#5a8a4a', pitch=.01)
            [tube([(0, .038, z+q-.003), (.036, .0, z+q), (0, -.0365, z+q), (-.036, 0, z+q), (0, .038, z+q-.003)], .0018, 'rope', 5, 4) for q in (.05, .19)]
    # string of crackers and a matchbox
    for i in range(12):
        a = i*.42; y, x = -.17+.035*math.sin(a), .1+i*.016
        for s in sides():
            with at(x, y+s*.018, .0085, (0, 0, s*18)):
                cyl(.008, .034, m='paper#c0202a', axis='y', seg=16, b=.0008); [cyl(.0083, .003, (0, q*.012, 0), 'gold', axis='y', seg=16) for q in sides()]
    cord([(.09+i*.016, -.17+.035*math.sin(i*.42), .012) for i in range(13)]+[(.32, -.2, .01)], .0022, pitch=.012)
    with at(-.2, -.18, 0, (0, 0, 24)):
        box(.054, .036, .015, m='paper#2f5ab8', b=.0008); box(.04, .024, .0008, (0, 0, .015), 'paper#f0d040', b=0); box(.05, .033, .012, (.014, 0, .0015), 'paper#e8dcc0', b=.0006); box(.0545, .0365, .0008, (0, -.0, .007), 'paper#6a3a2a', b=0) if False else None
        with at(.04, -.045, .0015, (0, 0, 50)):
            box(.045, .0022, .0022, m='pine', b=0); ball(.0028, (.0235, 0, .001), 'gloss#8a2018', s=(1.4, 1, 1), seg=10, rows=7)


@asset('play', 'karaoke-machine-party', PY+' tap-rhythm', 'singing microphone screen')
def _():
    k, g = 'plastic#17181b', 'gunmetal'
    extr(rrect(.5, .4, .035, 6), .9, (0, 0, .055), k, 'xy', b=.008); [box(.018, .37, .84, (s*.249, 0, .08), 'leather~.4#22242a', b=.004) for s in sides()]
    for x in sides():
        for y in sides():
            [box(.05, .05, .05, (x*.232, y*.182, z), g, b=.012) for z in (.05, .905)]; tube([(x*.2, y*.15, .055), (x*.2, y*.15, .035)], .012, 'steel', 10, 0); cyl(.028, .018, (x*.2, y*.15, .028), 'rubber', axis='x', seg=24)
    # speakers: basket, surround, cone, dust cap, ring light, grille bars
    for i, (z, c) in enumerate(((.24, '#ff3a9a'), (.6, '#3ad0ff'))):
        with at(0, -.2, z):
            lathe([(.15, .0), (.172, .002), (.174, .012), (.168, .018), (.15, .014)], m=g, seg=48, rot=(90, 0, 0)); torus(.158, .0055, (0, -.018, 0), 'glow'+c+'*1.5', axis='y', seg=48, seg2=7); lathe([(.15, .008), (.142, .017), (.128, .017), (.12, .006), (.045, -.03), (0, -.03)], m='rubber', seg=44, rot=(90, 0, 0)); [torus(.055+.016*q, .001, (0, .022-.0076*q, 0), 'rubber#2e3236', axis='y', seg=32, seg2=4) for q in range(4)]; ball(.046, (0, .024, 0), 'chrome' if i else 'rubber#3a3e44', s=(1, .5, 1), seg=24, rows=10)
            [bolt((.162*math.cos(a), -.012, .162*math.sin(a)), .0055, 'y') for a in np.arange(8)*TAU/8+.39]
    [cyl(.032, .012, (s*.19, -.2, .42), 'black', axis='y', seg=28) for s in sides()]; [torus(.032, .004, (s*.19, -.207, .42), 'chrome', axis='y', seg=30, seg2=8) for s in sides()]
    # mixing deck: knobs with pointers, faders, meters, card slot
    hull([(x, y, z) for x in (-.255, .255) for y, z in ((-.2, .955), (.2, .955), (.2, 1.06), (.16, 1.07), (-.2, .985))], g, soft=8)
    with at(0, -.03, 1.026, (13.3, 0, 0)):
        for i in range(6):
            with at(-.2+i*.055, .055, 0, (0, 0, -50+i*25)):
                lathe([(.018, 0), (.0165, .004), (.015, .02), (.013, .023), (0, .023)], m='plastic#3a3d42', seg=40, flute=(14, .05)); box(.0025, .012, .001, (0, .006, .0232), 'white', b=0)
            [box(.0012, .004, .0006, (-.2+i*.055+.0235*math.sin(a), .055+.0235*math.cos(a), .0004), 'white', (0, 0, -math.degrees(a)), b=0) for a in np.linspace(-2.2, 2.2, 7)]
        for i in range(5):
            x = -.2+i*.045; box(.005, .09, .001, (x, -.05, 0), 'black', b=0); box(.018, .012, .012, (x, -.05+.03*math.sin(i*2.1), .001), 'chrome', b=.002)
        for i in range(2):
            [box(.014, .0065, .002, (.08+i*.022, -.095+j*.0105, 0), 'glow'+('#4aff6a' if j < 9 else '#ffd040' if j < 12 else '#ff4a3a')+('*1.2' if j < 11-3*i else '*.15'), b=0) for j in range(15)]
        [extr(rrect(.03, .02, .004, 3), .004, (.165+(i % 2)*.038, -.08+(i//2)*.03, 0), 'glow'+c+'*.9', 'xy', b=.001) for i, c in enumerate(('#ff3a9a', '#3ad0ff', '#ffd040', '#5aff8a', '#a06aff', '#ff7a3a'))]
    # screen on a tilting neck, showing a lyric
    tube([(0, .15, 1.04), (0, .16, 1.14)], .022, 'chrome', 14, 0)
    with node('screen', 0, .15, 1.12, (-8, 0, 0)):
        extr(rrect(.6, .38, .02, 5, 0, .19), .034, m=k, b=.006); extr(rrect(.56, .33, .008, 4, 0, .195), .004, (0, -.017, 0), 'glow#2a1a6a*.8', b=0); Y = -.0205
        for i in range(24):
            h = .012+.05*abs(math.sin(i*1.1))*abs(math.cos(i*.37)); box(.014, .0016, h, (-.253+i*.022, Y, .036), 'glow'+('#ff3a9a', '#c84aff', '#3ad0ff')[i*3//24]+'*1.2', b=0)
        sign('SING', .075, (-.02, Y, .24), 'glow#ffffff*1.5', t=.002); sign('ALONG', .042, (-.09, Y, .17), 'glow#ffd040*1.5', t=.002); sign('NOW', .042, (.09, Y, .17), 'glow#9a90d8*1.0', t=.002); box(.36, .0016, .006, (0, Y, .14), 'glow#5a4ab0*.8', b=0); box(.21, .002, .006, (-.075, Y-.0006, .1403), 'glow#ff3a9a*1.4', b=0); ball(.008, (.03, Y-.001, .143), 'glow#ffffff*1.5', s=(1, .3, 1), seg=16, rows=9)
        for x in sides():
            tube([(x*.21, Y, .255), (x*.21, Y, .3), (x*.235, Y, .307), (x*.235, Y, .262)], .0024, 'glow#ff9ad0*1.4', 5, 0); [ball(.0085, (x*.21-.006+q*.025, Y, .254+q*.007), 'glow#ff9ad0*1.4', s=(1.2, .2, .9), seg=12, rows=7) for q in (0, 1)]
    # two mesh-headed microphones on clips, with coiled leads
    for s in sides():
        with at(s*.29, -.1, .87, (-12, s*8, 0)):
            box(.05, .04, .02, (-s*.025, .0, .0), g, b=.004); torus(.021, .005, (0, 0, .02), g, seg=24, seg2=8); lathe([(0, -.1), (.012, -.1), (.0135, -.09), (.0175, .08), (.0205, .095), (.0205, .105), (0, .105)], m='plastic'+('#c8283e' if s > 0 else '#2f6ab8'), seg=30); box(.006, .004, .02, (0, -.0165, .03), 'chrome', b=.001)
            ball(.0295, (0, 0, .13), 'steel#8a8e94', s=(1, 1, 1.08), seg=24, rows=13); [tube([(.0302*math.cos(e)*math.cos(a+e*q*1.2), .0302*math.cos(e)*math.sin(a+e*q*1.2), .13+.0326*math.sin(e)) for e in np.linspace(-1.1, 1.35, 7)], .0009, 'chrome', 4, 0) for a in np.arange(12)*TAU/12 for q in sides()]; torus(.03, .0035, (0, 0, .13), 'chrome', seg=36, seg2=8)
        q = [(s*.29, -.085, .77)]+[(s*(.3+.013*math.cos(t)), -.08+.013*math.sin(t), .74-.0075*t) for t in np.linspace(0, 44, 66)]+[(s*.28, -.1, .3), (s*.255, -.12, .27)]; tube(q, .0032, 'rubber', 5, 0)


@asset('play', 'photo-booth-curtain', PY+' life-sim', 'pictures arcade fun')
def _():
    r, w, ch = 'gloss#c02a40', 'gloss#f0ebe0', 'chrome'
    extr(rrect(1.74, .94, .06, 6), .1, m=g_(), plane='xy', b=.015); extr(rrect(.76, .88, .05, 6, -.46, 0), 1.86, (0, 0, .1), r, 'xy', b=.012); box(.06, .88, 1.86, (.825, 0, .1), r, b=.015); box(1.7, .05, 1.86, (0, .42, .1), r); extr(rrect(1.76, .96, .06, 6), .15, (0, 0, 1.95), r, 'xy', b=.02); box(.92, .82, .02, (.37, 0, .1), 'rubber#3a3a40'); box(.9, .02, 1.8, (.37, .385, .12), 'plaster#d8d2c4', b=0)
    [tube([(-.84 if s < 0 else .855, -.445, z) if False else p for p in ((-.85, -.47, z), (.86, -.47, z))], .011, ch, 10, 0) for s in (1,) for z in (1.965, 2.085)]; [box(.012, .885, 1.8, (-.842, 0, .13), 'gloss#a02236', b=.003) for _ in (0,)]
    for z in (.32, .46, .6):
        box(.77, .012, .035, (-.46, -.44, z), w, b=.004) if z < .5 else None
    # lit marquee ringed by bulbs
    extr(rrect(1.66, .36, .08, 8, 0, .18), .14, (0, -.36, 2.1), r, b=.015); extr(rrect(1.52, .24, .05, 8, 0, .18), .012, (0, -.432, 2.1), 'glow#fff0d0*.75', b=.003); sign('PHOTO', .15, (0, -.445, 2.205), 'gloss#c02a40', t=.02, w=.034, wide=1.25, edge='gloss#3a0f18')
    o = rrect(1.6, .3, .065, 8, 0, 2.28); l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.vstack([o, o[:1]]), axis=0), axis=1))]; oo = np.vstack([o, o[:1]])
    for i in range(32):
        x, z = (np.interp(l[-1]*i/36, l, oo[:, j]) for j in (0, 1)); cyl(.016, .012, (x, -.433, z), 'brass', axis='y', seg=14); ball(.0155, (x, -.443, z), 'glow#ffe8a8*1.5', s=(1, 1.1, 1), seg=14, rows=9)
    # pleated curtain on rings, stool, lens panel inside
    p = sheet(lambda u, v: (-.055+.6*u, -.4+.032*math.sin(u*TAU*8+.4*math.sin(v*5))*(.55+.45*v)+.012*v, 1.87-1.42*v-.01*math.cos(u*TAU*8)), 96, 10, 'cloth~.7#2a2a5a', .008); shade(p, np.clip(.72+9*(-.4-p.V[:, 1]), .4, 1)[:, None]); rod((-.08, -.4, 1.9), (.8, -.4, 1.9), .012, ch, seg=16); [torus(.0175, .003, (-.055+.6*(i+.5)/9, -.4, 1.89), 'brass', axis='x', seg=16, seg2=6) for i in range(9)]
    with at(.45, .05, .12):
        lathe([(0, 0), (.13, 0), (.13, .01), (.03, .03), (.022, .06), (.022, .34), (0, .34)], m=ch, seg=36); tube([(.0225*math.cos(t), .0225*math.sin(t), .1+.0035*t*2) for t in np.linspace(0, 34, 90)], .002, ch, 5, 0); lathe([(0, 0), (.16, 0), (.17, .012), (.17, .045), (.155, .06), (0, .064)], (0, 0, .34), 'leather~.6#1e1e22', 40); torus(.171, .006, (0, 0, .353), ch, seg=44, seg2=8)
    # sample strips, instructions, coin slot, delivery chute
    box(.56, .016, .82, (-.46, -.437, .98), 'metal#c8ccd0', b=.004); extr(rrect(.52, .78, .015, 5, 0, .39), .006, (-.46, -.446, 1.0), 'paper~.15#f4efe2', b=0)
    F_ = (('#a8d0f0', '#e0a880', '#4a2a1a', '#4a5a8a'), ('#f0d0a0', '#8a5a3a', '#17120f', '#b8404a'), ('#c8f0b0', '#f0c8a8', '#c8a040', '#3a8a6a'), ('#f0b0c8', '#c88a60', '#6a3420', '#e8b030'))
    for c in range(2):
        with at(-.6+c*.17, -.4505, 1.04, (0, (-2, 2)[c], 0)):
            box(.145, .003, .7, m='paper#fbf8f0', b=0)
            for i in range(4):
                bg, sk, hr, tp = F_[(i+c*2) % 4]
                with at(0, -.002, .025+i*.168):
                    box(.122, .002, .148, m='paper'+bg, b=0); extr(np.vstack([[(-.05, 0), (.05, 0)], [(.05*math.cos(t), .042*math.sin(t)**.6) for t in np.linspace(.1, math.pi-.1, 12)]]), .003, (0, -.0015, .0006), 'paper'+tp, b=0); box(.018, .003, .03, (0, -.0022, .035), 'paper'+sk, b=0); ball(.027, (0, -.002, .078), 'paper'+sk, s=(.88, .1, 1.1), seg=24, rows=12); extr(spline([(-.028, .076), (-.03, .1), (-.012, .116), (.014, .116), (.03, .1), (.027, .076), (.022, .094), (0, .1), (-.022, .094)], 3, True), .003, (0, -.0035, 0), 'paper'+hr, b=0); [ball(.0032, (s*.0095, -.005, .082), 'black', s=(1, .2, 1), seg=8, rows=5) for s in sides()]; tube([(-.01, -.0052, .068), (0, -.0055, .064-.003*(i % 2)), (.01, -.0052, .068)], .0012, 'paint#a83a3a', 4, 3)
    with at(-.265, -.4505, 1.02):
        [(cyl(.02, .003, (0, 0, .62-i*.2), 'paint#c02a40', axis='y', seg=24), sign(str(i+1), .02, (0, -.002, .61-i*.2), 'white', t=.0012), [box(rand(.07, .12), .002, .006, (0, 0, .575-i*.2-.014*k), 'black', b=0) for k in range(5)]) for i in range(3)]
    with at(-.62, -.44, .68):
        box(.13, .02, .2, m='steel', b=.004); box(.006, .012, .04, (-.03, -.008, .12), 'black', b=0); extr(circ(.022, 28, .03, .14), .01, (0, -.012, 0), 'gloss#d83a30', b=.003); box(.07, .012, .05, (0, -.008, .02), 'black', b=.004); sign('$2', .024, (.0, -.0115, .062), 'black', t=.0012) if False else sign('2', .026, (-.03, -.0115, .07), 'black', t=.0012)
    box(.16, .05, .2, (-.33, -.45, .66), 'steel', b=.008); box(.1, .02, .15, (-.33, -.471, .685), 'black', b=.003); box(.055, .003, .13, (-.33, -.483, .7), 'paper#fbf8f0', (-8, 0, 0), b=0); [box(.045, .002, .026, (-.33, -.485, .708+i*.03), 'paper#a8c0d8', (-8, 0, 0), b=0) for i in range(4)]; tube([(-.4, -.47, .665), (-.33, -.505, .663), (-.26, -.47, .665)], .006, ch, 9, 4)
    [bolt((x, -.441, z), .009, 'y', ch) for x in (-.78, -.14) for z in (.2, 1.88)]


def g_():
    return 'gunmetal'


@asset('play', 'bouncy-castle-inflatable', PY+' physics-sandbox', 'kids jump fair')
def _():
    r, y, b = 'gloss#d82c40', 'gloss#eec028', 'gloss#3280d0'
    def log(p, q, R, m, n=14):
        """Air-filled tube: domed ends, puckered at the welded seams."""
        p, q = np.array(p, float), np.array(q, float); L_ = np.linalg.norm(q-p); M = frame(p, q-p, (0, 0, 1) if abs((q-p)[2]) < .9*L_ else (0, 1, 0)); S.stack.append(S.stack[-1] @ M)
        k = max(2, int(L_/.62)); X = np.linspace(R*.55, L_-R*.55, k*4+1); prof = [(0, 0), (R*.45, R*.05), (R*.8, R*.22)]+[(R*(1-.055*(abs(math.cos(math.pi*k*(x-X[0])/(X[-1]-X[0])))**5)), x) for x in X]+[(R*.8, L_-R*.22), (R*.45, L_-R*.05), (0, L_)]
        lathe(prof, m=m, seg=n, axis='x', soft=80); S.stack.pop()
    [log((-1.8+i*.4, -1.78, .3), (-1.8+i*.4, 1.75, .3), .235, b if i % 2 else y, 12) for i in range(10)]; extr(rrect(3.98, 3.7, .2, 5), .26, m=b, plane='xy', b=.09)
    for x in sides():
        [log((x*1.92, -1.6, .62+i*.33), (x*1.92, 1.7, .62+i*.33), .2, r if i % 2 else y) for i in range(4)]
    [log((-1.8, 1.8, .62+i*.33), (1.8, 1.8, .62+i*.33), .2, r if i % 2 else y) for i in range(4)]
    for x in sides():
        for q in sides():
            with at(x*1.95, q*1.72, 0):
                lathe([(0, .02), (.33, .02), (.38, .08)]+[(.385-.03*abs(math.cos(math.pi*(z-.08)/.56))**6, z) for z in np.linspace(.08, 2.32, 19)]+[(.36, 2.42), (.3, 2.46), (0, 2.46)], m=r, seg=26, soft=80); torus(.35, .115, (0, 0, 2.5), y, seg=30, seg2=10)
                for i in ring(8, .36):
                    ball(.1, (0, 0, 2.68), y, s=(.8, 1, 1.15), seg=10, rows=6)
                lathe([(.36, 0), (.42, .05), (.4, .16), (.29, .3), (.27, .34), (.27, .44), (.17, .62), (.155, .66), (.14, .74), (.05, .98), (0, 1.02)], (0, 0, 2.6), b, 26, soft=80); rod((0, 0, 3.55), (0, 0, 3.95), .014, 'steel'); ball(.028, (0, 0, 3.96), 'gold'); sheet(lambda u, v: (.014+.36*u, .035*math.sin(u*8+q)*u, 3.9-.13*u*(1-0)-(.24*(1-u))*v), 12, 3, r, .006)
                extr(np.vstack([[(-.1, 0), (.1, 0)], arc(.1, 0, 180, 10, 0, .22)]), .02, (0, -.388, 1.55), 'gloss#1c3f78', b=.004); [torus(.028, .009, (.375*math.cos(a), .375*math.sin(a), .16), 'steel', axis='z', seg=16, seg2=6) for a in (.8, 2.4, 3.9, 5.5)]
    # entrance arch with a sign, side netting, step, eyelets, blower, pegs
    tube([(-1.6, -1.74, 1.95), (-1.0, -1.76, 2.42), (0, -1.78, 2.66), (1.0, -1.76, 2.42), (1.6, -1.74, 1.95)], [.2]*3, y, 18, 6); extr(spline([(-.95, 2.28), (0, 2.5), (.95, 2.28), (.95, 2.72), (0, 2.96), (-.95, 2.72)], 6, True), .1, (0, -1.98, 0), 'gloss#f4efe2', b=.03); sign('JUMP', .3, (0, -2.05, 2.44), r, t=.04, w=.062)
    for x in sides():
        for i in range(13):
            tube([(x*1.92, -1.35+i*.225, 1.78), (x*1.92, -1.35+i*.225, 2.5)], .007, 'rope', 5, 0)
        [tube([(x*1.92, -1.4, z), (x*1.92, 1.4, z)], .007, 'rope', 5, 0) for z in (1.95, 2.13, 2.31, 2.5)]
    [log((-.85, -1.98-.32*i, .23-.05*i), (.85, -1.98-.32*i, .23-.05*i), .2-.04*i, (y, r, y)[i]) for i in range(3)]
    with at(2.75, 1.2, 0):
        extr(spline([(-.2, 0), (.2, 0), (.24, .2), (.12, .42), (-.12, .42), (-.24, .2)], 4, True), .3, m='plastic#e8a020', b=.04); lathe([(.1, 0), (.15, 0), (.15, .02), (.1, .02)], (0, -.15, .22), 'black', 30, (90, 0, 0)); [torus(.028*k, .004, (0, -.165, .22), 'steel', axis='y', seg=26, seg2=5) for k in range(1, 6)]; tube([(-.1, 0, .42), (-.09, 0, .5), (.09, 0, .5), (.1, 0, .42)], .015, 'black', 9)
    q = [(2.55, 1.2, .2), (2.35, 1.18, .17), (2.15, 1.22, .16), (1.95, 1.2, .16)]; tube(q, .13, 'cloth#8a9098', 14, 4); [torus(.133, .012, tuple(p), 'cloth#6a7078', axis='x', seg=22, seg2=6) for p in spline(q, 4)[1:-1]]
    for x in sides():
        for q in sides():
            e = (x*2.75, q*2.35, .06); cord([(x*2.2, q*2.0, 1.4), e], .014, sm=0); tube([(e[0]+x*.05, e[1]+q*.04, 0), (e[0], e[1], .12)], .014, 'steel', 8, 0)


@asset('play', 'mask-carnival-venetian', PY+' visual-novel', 'masquerade costume')
def _():
    with at(0, 0, .3):
        eye = lambda x, z: min(((x-s*.046)/.0265)**2+((z-.004-.18*abs(x-s*.046)*(1 if s*(x-s*.046) > 0 else -.4))/.0135)**2 for s in sides())
        def f(u, v):
            a = (u-.5)*2.6; k = abs(2*u-1)
            top = .05+.016*math.sin(min(1, k*1.5)*math.pi)+.03*k**3-.016*math.exp(-(k/.16)**2); bot = -.043+.02*math.exp(-(k/.2)**2)*-1+.026*k**2+.012*math.exp(-((k-.42)/.18)**2)*-1
            z = bot+(top-bot)*v; x = .118*math.sin(a); nose = .024*math.exp(-(x/.0135)**2)*np.clip((.02-z)/.05, 0, 1)**.7; brow = .006*math.exp(-((abs(x)-.045)/.03)**2-((z-.028)/.009)**2); chk = .006*math.exp(-((abs(x)-.055)/.03)**2-((z+.03)/.012)**2)
            return x, -.095*math.cos(a)-nose-brow-chk, z
        nu, nv = 92, 34
        V = np.array([f(i/nu, j/nv) for j in range(nv+1) for i in range(nu+1)]); inside_ = np.array([eye(x, z) for x, y_, z in V])
        # pull the rim of each eye hole onto a clean almond
        for s in sides():
            near = (inside_ < 1.0) & (inside_ > .45) & (np.sign(V[:, 0]) == s); d = V[near]-[s*.046, 0, .004]; V[near, 0] = s*.046+d[:, 0]/np.sqrt(inside_[near]); V[near, 2] = .004+d[:, 2]/np.sqrt(inside_[near])
        keep = []
        for i in range(nu):
            for j in range(nv):
                q = [j*(nu+1)+i, j*(nu+1)+i+1, (j+1)*(nu+1)+i+1, (j+1)*(nu+1)+i]
                keep += [t for t in ((q[0], q[1], q[2]), (q[0], q[2], q[3])) if inside_[list(t)].min() >= .45]
        # harlequin diamonds in two glazes with a crackled gold ground
        dia = ((np.floor(V[:, 0]/.03+V[:, 2]/.04)+np.floor(V[:, 0]/.03-V[:, 2]/.04)) % 2)[:, None]; fade = np.clip(np.abs(V[:, 0:1])/.11, 0, 1)
        T = np.where(V[:, 0:1] < 0, lin('#6a1a5c'), lin('#8a2478'))*(1-.35*fade)
        emit(V, keep, 'gloss#ffffff', soft=80, tint=T); emit(V+[0, .0035, 0], [k[::-1] for k in keep], 'gold', soft=80)
        P = lambda x, z: (x, f(.5+math.asin(max(-1, min(1, x/.118)))/2.6, np.clip((z+.045)/.1, 0, 1))[1]-.0012, z)
        def onto(x, z):
            u = .5+math.asin(max(-.96, min(.96, x/.118)))/2.6; vs = np.linspace(0, 1, 24); zs = [f(u, v)[2] for v in vs]; v = float(np.interp(z, zs, vs)); p = f(u, v); return p[0], p[1]-.0012, p[2]
        for s in sides():
            for g, r in ((1.12, .0026), (1.42, .0011)):
                tube([onto(s*.046+.0265*g*math.cos(t), .004+(.0135*g+.0022*(g > 1.3))*math.sin(t)+.18*abs(.0265*math.cos(t))*(1 if s*math.cos(t) > 0 else -.4)) for t in np.arange(30)*TAU/30], r, 'gold', 7, 0, True)
            # scrolls painted in raised gold
            for x0, z0, k, dirn in ((.084, -.014, .013, 1), (.092, .03, .011, -1), (.02, .043, .009, 1)):
                tube([onto(s*(x0+k*(1-t/9.5)*math.cos(t*dirn)), z0+k*(1-t/9.5)*math.sin(t*dirn)) for t in np.linspace(0, 8.4, 26)], [.0015, .0013, .0008], 'gold', 6, 0)
            tube([onto(s*x, z) for x, z in ((.006, .02), (.022, .03), (.05, .032), (.078, .026), (.1, .03))], .0014, 'gold', 6, 4)
            for i in range(7):
                ball(.0026, onto(s*(.03+.011*i), -.034+.0045*abs(i-3)*.5+.002*i), 'gem#e8f0f4', seg=10, rows=7)
            ball(.0065, onto(s*.1, .012), 'gem#c02a6a', s=(1, .6, 1.25), seg=16, rows=10); tube([onto(s*.1+.0085*math.cos(t), .012+.0105*math.sin(t)) for t in np.arange(16)*TAU/16], .0013, 'gold', 6, 0, True)
            extr(rrect(.012, .004, .0015, 3), .001, (s*.1125, -.026, .0), 'gold', rot=(0, 0, s*70)) if False else None
        for v in (0, 1):
            Q = [f(u, v) for u in np.linspace(0, 1, 70)]; cord(Q, .0032, 'gold', 0, pitch=.012)
        cx = onto(0, .036); ball(.0125, (0, cx[1]-.001, .044), 'gem#18a890', s=(.8, .5, 1.2), seg=26, rows=16); tube([(.0118*math.cos(t), cx[1]+.001, .044+.0165*math.sin(t)) for t in np.arange(22)*TAU/22], .002, 'gold', 8, 0, True); [ball(.0021, (.0145*math.cos(t), cx[1]+.0005, .044+.0192*math.sin(t)), 'gem#f4f8fa', seg=9, rows=6) for t in np.arange(14)*TAU/14]
        # fan of ostrich and pheasant feathers
        for i in range(11):
            a = -.95+i*.19; k = 1-.22*abs(a)
            big = i % 2 == 0; c = (('#0f6a5c', '#38c8a8') if big else ('#8a2478', '#e86ab0')); L_ = (.23 if big else .17)*k
            q = spline([(.028*math.sin(a), -.088+.004*(i % 2), .052), (.55*L_*math.sin(a), -.075, .05+.6*L_*math.cos(a)), (L_*1.05*math.sin(a), -.045+.01*(i % 2), .05+L_*math.cos(a)), (L_*1.22*math.sin(a), -.075, .05+L_*1.02*math.cos(a))], 4)
            tube(q, [.0014, .0005], 'gold', 5, 0)
            for j in range(1, len(q)):
                d = q[j]-q[j-1]; d /= np.linalg.norm(d); w = np.cross(d, (0, 1, 0)); t = j/len(q)
                for s in sides():
                    for o in (0, .5):
                        l = (.034 if big else .026)*math.sin(math.pi*min(1, .22+.72*t))**.7; feather(l, .011, M=frame(q[j-1]+(q[j]-q[j-1])*o, d*.75+w*s*.85+np.array((0, -.25, -.12)), (0, -1, 0)), c=c, n=3, seed=j+i, notch=.02)
            if not big:
                ball(.006, tuple(q[-3]+np.array((0, -.004, 0))), 'gem#e0b030', s=(1, .3, 1.4), seg=12, rows=7)
        for s in sides():
            tube([(s*.112, -.03, -.0), (s*.118, .02, -.06), (s*.1, .04, -.15)] if s < 0 else [(s*.112, -.03, 0), (s*.125, .0, -.02)], .003, 'cloth~.2#8a2478', 5, 6, flat=2.2)
    # turned handle with ribbon wrap and tassel
    with at(.121, -.03, .285, (0, 176, 0)):
        lathe([(0, -.03), (.005, -.028), (.0062, 0), (.0042, .01), (.0045, .16), (.007, .165), (.007, .172), (.0045, .18), (.0078, .215), (.0065, .25), (.0095, .262), (.0065, .275), (0, .28)], m='gold', seg=22, sm=2); tube([(.0056*math.cos(t), .0056*math.sin(t), .015+.0036*t) for t in np.linspace(0, 40, 130)], .0018, 'cloth~.2#8a2478', 5, 0, flat=1.8)


# ---- winter holidays
XM = 'life-sim merge-puzzle match-3 endless-runner'


@asset('nature', 'christmas-tree-decorated', XM, 'holiday festive ornaments')
def _():
    cyl(.045, .5, (0, 0, .05), 'bark'); lathe([(0, 0), (.15, 0), (.155, .01), (.19, .2), (.205, .215), (.205, .24), (.185, .24), (.175, .2), (0, .2)], m='gloss#b81f28', seg=36); [torus(r, .006, (0, 0, z), 'gold', seg=36, seg2=7) for r, z in ((.158, .02), (.206, .228))]; bow(.2, 'gold', (0, -.19, .13), (78, 0, 0), loops=1)
    R = lambda z: .8*(1-(z-.36)/1.84)**.92+.015
    lathe([(0, .36), (R(.5)*.4, .5), (R(1.2)*.38, 1.2), (.03, 2.05), (0, 2.1)], m='leaf#0c2014', seg=14, flute=(7, .12))
    Q, g = [], np.random.default_rng(4)
    for j in range(17):
        z = .4+j*.1; r = R(z); n = max(5, int(16*r+5))
        for i in range(n):
            a = (i+.5*(j % 2))*TAU/n+g.normal(0, .06); e = r*g.uniform(.9, 1.08); c = np.array((math.cos(a), math.sin(a), 0)); w = np.array((-c[1], c[0], 0)); o = np.array((0, 0, z+.14*r+.03)); f = lambda t: o+c*e*t+np.array((0, 0, -.27*e*t+.2*e*t*t))
            Q += [[f(.2), f(.68)], [f(.52), f(1)]]; Q += [[f(t), f(t)+(c*.75+w*q*.62)*(e*l+.05)*1.25+np.array((0, 0, -.015))] for t, l in ((.2, .42), (.42, .4), (.66, .3)) for q in sides()]
    bough(Q, .2); bough([[(0, 0, 1.9), (0, 0, 2.16)], [(0, 0, 1.8), (.06, .03, 2.04)], [(0, 0, 1.8), (-.05, .04, 2.04)], [(0, 0, 1.8), (.0, -.06, 2.04)]], .16, cross=True)
    C_ = ('#c8202a', '#e8b830', '#3a78d0', '#dfe4ec')
    for i in range(46):
        t = ((i+.5)/46)**1.15; z = .44+1.5*t; a = i*2.4; r = R(z)*1.05+.02; x, y = r*math.cos(a), r*math.sin(a)
        if i % 5 == 2:
            with at(x, y, z-.035, (0, 0, math.degrees(a)+90)):
                tube([(0, 0, 0), (0, 0, .06), (.012, 0, .078), (.026, 0, .068), (.026, 0, .05)], .006, 'gloss#f4f0ea', 7, 4); [torus(.0062, .0022, (0, 0, .008+.013*k), 'gloss#c8202a', rot=(0, 25, 0), seg=9, seg2=5) for k in range(5)]
        elif i % 5 == 4:
            lathe([(0, -.05), (.007, -.03), (.022, -.008), (.026, .012), (.014, .03), (.005, .034), (0, .034)], (x, y, z-.03), 'gem'+C_[i % 4], 14, sm=2, flute=(7, .06)); cyl(.006, .008, (x, y, z+.003), 'gold', seg=8)
        else:
            k = 'gloss' if i % 2 else 'gem'; ball(.034, (x, y, z-.034), k+C_[i % 4], seg=16, rows=10); cyl(.009, .009, (x, y, z-.003), 'gold', seg=9); torus(.0344, .0022, (x, y, z-.034), 'gold', seg=16, seg2=4) if i % 3 == 0 else None
    # string of warm bulbs, bead garland and a faceted star
    H = lambda k, n, off: (lambda t: (R(.44+1.6*t)*.99*math.cos(k*t+off), R(.44+1.6*t)*.99*math.sin(k*t+off), .44+1.6*t))
    f = H(36, 0, 0); tube([f(t) for t in np.linspace(0, 1, 110)], .0028, 'plastic#143a20', 3, 0); [lathe([(0, -.004), (.006, 0), (.0075, .01), (.004, .021), (0, .026)], tuple(np.array(f(t))-[0, 0, .012]), 'glow#ffd070*2', 7) for t in np.linspace(.01, .99, 62)]
    f = H(25, 0, 2); [ball(.0095, f(t), 'gold', seg=7, rows=5) for t in np.linspace(0, 1, 120)**.8]
    with at(0, 0, 2.28):
        q = star(5, .13, .055); V = [(0, -.04, 0), (0, .04, 0)]+[(x, 0, z) for x, z in q]; emit(np.array(V), [t for i in range(10) for t in ((0, 2+(i+1) % 10, 2+i), (1, 2+i, 2+(i+1) % 10))], 'glow#ffd850*.9', soft=4); cyl(.016, .1, (0, 0, -.14), 'gold', r2=.024, seg=14)


@asset('creatures', 'reindeer-red-nose', XM, 'christmas holiday deer')
def _():
    c, b, sk = '#8f6a4c', '#e0cba8', '#4a3426'
    P = [L([(0, .44, .9), (0, .2, .87), (0, -.12, .87), (0, -.33, .92)], [.15, .185, .185, .17], c), E((0, .02, .77), (.13, .26, .1), b, .06), L([(0, -.3, .98), (0, -.46, 1.1), (0, -.55, 1.27)], [.155, .11, .08], c, .08), E((0, -.42, .93), (.105, .1, .14), '#efe0c4', .07), E((0, -.6, 1.3), (.072, .09, .075), c, .04), C((0, -.64, 1.28), (0, -.82, 1.2), .058, .04, c, .04), E((0, -.835, 1.185), (.042, .04, .035), b, .02)]+mir(E((.052, -.62, 1.325), (.02, .035, .018), c, .015), E((.115, .42, .9), (.08, .14, .14), c, .06)); F_ = []
    P += [cut(E((s*.018, -.872, 1.19), (.007, .012, .008)), .004) for s in sides()]+[cut(C((-.034, -.85, 1.168), (.034, -.85, 1.168), .004, .004), .004)]
    for s in sides():
        for hind in (0, 1):
            a, p, d = leg4(s, .105, .42 if hind else -.3, .86 if hind else .84, .043, c, sk, hind, swing=(.1 if (s > 0) ^ hind else -.08), lift=.16 if s > 0 and not hind else 0); P += a; F_.append((p, d))
    s_ = sculpt(P, .05, 118, 'fur#ffffff', relief=lambda V, N: .003*ripple(V, 26, 3, (1, 1, .5)), paint=lambda V, N, T: T*np.clip(.92+.14*ripple(V, 9, 5), .75, 1.1)[:, None])
    fl = lambda P: np.stack([0*P[:, 0], .6-(P[:, 1] < -.3)*.3, -1+0*P[:, 0]], 1)
    fur(lambda P: np.where(P[:, 2] < .45, .022, .04), fl, n=2300, w=.8, lift=.2, vary=.1, where=lambda P: (P[:, 2] > .16) & (P[:, 1] > -.6))
    nk = lambda V: np.exp(-((V[:, 1]+.42)/.16)**2)*np.exp(-((V[:, 2]-.93)/.2)**2)
    hairs((s_[0], s_[1], s_[2], np.clip(s_[3]+(lin('#efe2c8')-s_[3])*np.clip(nk(s_[0])*1.3, 0, 1)[:, None], 0, 1)), 620, .15, .05, fl, .16, where=lambda P: (P[:, 1] < -.24) & (P[:, 1] > -.56) & (P[:, 2] > .74) & (P[:, 2] < 1.2), tips=1.12)
    [hoof(p, d, .036, cloven=True) for p, d in F_]
    [leaf(.09, .05, (0, .56, .98), 'fur'+q, (a, 60, 90), droop=.4, t=.01) for q, a in ((c, 0), ('#f4ead8', 180))]; tube([(0, .52, .98), (0, .6, .97), (0, .63, .9)], [.03, .036, .008], 'fur#efe0c4', 9, 4)
    ball(.034, (0, -.868, 1.215), 'glow#ff2a1a*1.1', s=(1.1, .9, .9), seg=22, rows=14); eyes(.058, -.665, 1.325, .0165)
    for s in sides():
        sheet(lambda u, v: (s*(.055+.15*u), -.555+.03*u-.028*math.sin(math.pi*v), 1.355+.03*u+(v-.5)*.07*math.sin(math.pi*(.15+.85*(1-u))**.8)), 8, 6, 'fur'+c, .01); sheet(lambda u, v: (s*(.075+.105*u), -.572+.03*u-.02*math.sin(math.pi*v), 1.358+.03*u+(v-.5)*.036*math.sin(math.pi*(.15+.85*(1-u))**.8)), 6, 4, 'fur#e8c8b0', .004)
        # palmate antlers with brow tines
        A = [L([(s*.035, -.575, 1.36), (s*.12, -.5, 1.47), (s*.2, -.46, 1.62), (s*.2, -.53, 1.8), (s*.13, -.6, 1.9)], [.017, .015, .014, .012, .006], '#9c7a52', .01, 6), L([(s*.06, -.56, 1.4), (s*.05, -.68, 1.43), (s*.04, -.75, 1.5)], [.012, .01, .005], '#c8a878', .012), L([(s*.05, -.67, 1.43), (s*.09, -.74, 1.47)], [.009, .004], '#c8a878', .01), L([(s*.17, -.475, 1.55), (s*.24, -.6, 1.6), (s*.25, -.65, 1.69)], [.012, .009, .004], '#c8a878', .012), L([(s*.205, -.47, 1.68), (s*.29, -.44, 1.77), (s*.31, -.45, 1.86)], [.011, .009, .004], '#c8a878', .012), L([(s*.2, -.52, 1.79), (s*.27, -.53, 1.88), (s*.27, -.55, 1.95)], [.011, .008, .004], '#c8a878', .012)]
        sculpt(A, .012, 84, 'bone~.6#ffffff', relief=lambda V, N: .0015*ripple(V, 60, 2, (1, 1, .2)))
    # leather harness, sleigh bells and a holly sprig
    th = np.arange(30)*TAU/30; tube([(.152*math.cos(a), -.43+.075*math.sin(a)-.03, .985+.13*math.sin(a)) for a in th], .017, 'leather~.4#a81f26', 8, 0, True, flat=.45)
    for a in np.linspace(math.pi+.35, TAU-.35, 7):
        p = (.166*math.cos(a), -.475+.085*math.sin(a), .97+.135*math.sin(a)); ball(.021, p, 'gold', seg=14, rows=9); torus(.0212, .002, p, 'gold', seg=14, seg2=5)
    tube([(.192*math.cos(a), .03, .872+.198*math.sin(a)) for a in th], .014, 'leather~.4#a81f26', 8, 0, True, flat=.5); [tube([(s*.15, -.44, .96), (s*.19, -.2, .93), (s*.195, .03, .9)], .01, 'leather~.4#a81f26', 7, 4, flat=.5) for s in sides()]


@asset('vehicles', 'santa-sleigh-gifts', XM, 'christmas holiday')
def _():
    r = 'gloss#a81c26'
    for s in sides():
        tube([(s*.5, 1.25, .16), (s*.5, 1.1, .05), (s*.5, 0, .045), (s*.5, -1.25, .06), (s*.5, -1.68, .32), (s*.5, -1.7, .64), (s*.5, -1.5, .78), (s*.5, -1.36, .66), (s*.5, -1.46, .55)], [.033, .035, .035, .035, .034, .032, .028, .022, .014], 'gold', 12, 7)
        for y in (-.75, .05, .85):
            tube([(s*.5, y-.16, .07), (s*.49, y-.08, .16), (s*.47, y, .42)], .017, 'gold', 9, 5); tube([(s*.5, y+.16, .07), (s*.49, y+.08, .16), (s*.47, y, .42)], .017, 'gold', 9, 5); ball(.028, (s*.483, y, .27), 'gold', seg=14, rows=9)
        o = spline([(-1.0, .42), (.0, .4), (.9, .42), (1.22, .75), (1.36, 1.2), (1.32, 1.52), (1.16, 1.5), (1.02, 1.2), (.7, .98), (.1, .86), (-.6, .92), (-1.05, 1.15), (-1.32, 1.18), (-1.4, 1.0), (-1.26, .62)], 5, True)
        extr(o, .05, (s*.52, 0, 0), r, 'yz', b=.02); tube([(s*.535, y, z) for y, z in o], .021, 'gold', 8, 0, True)
        # raised acanthus scrolls and stars on the panels
        for y0, z0, k, d in ((-.72, .68, .15, 1), (.62, .66, .15, -1), (-.25, .62, .1, -1), (.2, .62, .1, 1)):
            tube([(s*.549, y0+k*(1-t/11)*math.cos(t*d+1), z0+k*(1-t/11)*math.sin(t*d+1)) for t in np.linspace(0, 9.6, 26)], [.012, .009, .006], 'gold', 6, 0); [leaf(.09, .045, (s*.552, y0+k*math.cos(d*(1+q)), z0+k*math.sin(d*(1+q))), 'gold', (90 if s > 0 else -90, 0, 90+q*40), droop=.1, t=.006) if False else None for q in range(1)]
        extr(star(5, .085, .036), .016, (s*.553, -.025, .73), 'gold', 'yz', b=.004); ball(.05, (s*.5, -1.42, 1.17), 'gold', seg=18, rows=12)
        rod((s*.46, -1.3, 1.12), (s*.46, -1.3, 1.36), .012, 'gold'); lamp(.24, (s*.46, -1.3, 1.34))
    box(.99, 2.1, .05, (0, -.05, .41), r); boards(.98, 1.6, 6, .018, (0, 0, .46), 'wood~.8#6a4028', along='y')
    sheet(lambda u, v: ((u-.5)*.99, -.95-.42*math.sin(v*1.5)**1.2, .44+.72*v), 4, 10, r, .04); sheet(lambda u, v: ((u-.5)*.99, .9+.4*v**.8, .44+1.02*v), 4, 10, r, .045); tube([(-.5, 1.3, 1.47), (.5, 1.3, 1.47)], .026, 'gold', 9, 0); tube([(-.5, -1.37, 1.17), (.5, -1.37, 1.17)], .026, 'gold', 9, 0)
    # buttoned velvet seat
    v_ = 'velvet~.6#f0e4d0'; box(.96, .34, .26, (0, -.18, .46), 'wood~.8#6a4028')
    def quilt(nx, ny, w, h, d):
        return lambda u, v: ((u-.5)*w, d*(math.sin(math.pi*u)*math.sin(math.pi*v))**.2*(.55+.45*(abs(math.sin(math.pi*nx*u))*abs(math.sin(math.pi*ny*v)))**.45), v*h)
    f = quilt(5, 2, .96, .46, .1); sheet(lambda u, v: (f(u, v)[0], -.44+f(u, v)[2], .72+f(u, v)[1]), 40, 14, v_, 0); g_ = quilt(5, 2, .96, .46, .09); sheet(lambda u, v: (g_(u, v)[0], .1-g_(u, v)[1]+.08*v, .76+g_(u, v)[2]), 40, 14, v_, 0); box(.95, .05, .46, (0, .135, .74), r, (-9, 0, 0), b=.012); [ball(.013, (-.288+i*.192, .055+.03*1, .99), 'gold', seg=10, rows=7) for i in range(4)]
    # sack of toys: gathered cloth, rope, presents, teddy and a candy cane
    p = lathe([(0, 0), (.36, 0), (.42, .12), (.43, .3), (.36, .52), (.24, .66), (.19, .7), (.22, .76), (.31, .84), (.3, .85), (.18, .76), (0, .72)], (0, .62, .46), 'cloth~.8#8a5230', 40, flute=(10, .05), sm=2); shade(p, np.clip(.95+.3*ripple(p.V, 5, 3, (1, 1, .3)), .6, 1.15)[:, None]); cord([(.205*math.cos(a), .62+.205*math.sin(a), 1.165) for a in np.arange(20)*TAU/20], .016, closed=True, sm=1)
    for i, (x, y, z, c, d, k) in enumerate(((-.17, .52, 1.2, '#2f74b8', '#f0f0ec', .2), (.14, .5, 1.2, '#3a9a50', '#e8304a', .17), (.0, .72, 1.24, '#e0a828', '#b81c26', .21), (-.3, .3, .47, '#7a4ac0', '#f0d040', .2), (.31, .33, .47, '#c8202a', '#f0ead8', .19))):
        with at(x, y, z, (10*i-10, 12-10*i, i*35) if i < 3 else (0, 0, i*23)):
            box(k, k, k*.85, m='gloss'+c, b=.004); [box(k*1.03 if q else k*.17, k*.17 if q else k*1.03, k*.87+.002*q, (0, 0, -.001), 'cloth~.3'+d, b=.001) for q in range(2)]; bow(k*.8, 'cloth~.3'+d, (0, 0, k*.87))
    with at(.19, .7, 1.22, (0, 0, 20)):
        sculpt([E((0, 0, .06), (.075, .065, .085), '#b07a48'), E((0, -.01, .185), (.064, .058, .058), '#b07a48', .012), E((0, -.06, .17), (.03, .026, .024), '#e0c090', .008), E((0, -.05, .07), (.045, .025, .055), '#e0c090', .01)]+mir(E((.05, 0, .24), (.024, .014, .024), '#b07a48', .008), L([(.06, 0, .11), (.105, -.05, .09)], [.027, .025], '#b07a48', .01)), .01, 52, 'leaf#ffffff'); fur(.022, n=420, w=.8, lift=.25); eyes(.024, -.058, .2, .0075); ball(.009, (0, -.087, .18), 'black', seg=10, rows=7)
    with at(-.02, .52, 1.28, (0, 14, 0)):
        q = spline([(0, 0, 0), (0, 0, .3), (.03, 0, .38), (.09, 0, .39), (.12, 0, .33)], 6); tube(q, .02, 'gloss#f4f0ea', 11, 0); [torus(.0204, .006, tuple(p), 'gloss#c8202a', rot=(20, math.degrees(math.atan2(t[0], t[2])), 0), seg=12, seg2=5) for p, t in zip(q[1::2], np.gradient(q, axis=0)[1::2])]


@asset('play', 'stocking-fireplace-mantel', XM, 'christmas holiday cosy')
def _():
    b = 'brick~.8#a05a44'
    [box(.36, .5, 1.12, (s*.655, 0, 0), b, b=.006) for s in sides()]; box(1.66, .5, .27, (0, 0, 1.08), b, b=.006); box(1.5, .4, 1.02, (0, .05, 1.43), b, b=.006); [extr([(-.055, 0), (.055, 0), (.085, .25), (-.085, .25)], .03, (i*.13, -.255, 1.085), 'stone~.5#b8aa94', b=.008, rot=(0, i*-0, 0)) if i == 0 else None for i in range(-3, 4)]
    box(.96, .05, 1.1, (0, .22, 0), 'soil#1a1512', b=0); [box(.03, .4, 1.1, (s*.465, .02, 0), 'soil#241d18', b=0) for s in sides()]; box(1.86, .94, .07, (0, -.17, -.03), 'stone~.7#6a645c', b=.015); beam((-.49, -.255, 1.06), (.49, -.255, 1.06), .03, .06, 'iron')
    box(1.8, .56, .05, (0, -.02, 1.33), 'wood~.8#6a4028', b=.01); box(1.96, .66, .055, (0, -.05, 1.38), 'wood~.8#6a4028', b=.018); [extr(spline([(0, 0), (-.14, 0), (-.15, -.05), (-.06, -.09), (-.05, -.18), (0, -.24)], 4, False), .1, (s*.76, -.25, 1.34), 'wood~.8#6a4028', 'yz', b=.01) for s in sides()]
    # grate, embers, split logs and fire
    for y in (-.14, .1):
        rod((-.36, y, .13), (.36, y, .13), .011, 'blackiron')
    for i in range(7):
        tube([(-.3+i*.1, -.2, .2), (-.3+i*.1, -.16, .12), (-.3+i*.1, .12, .12), (-.3+i*.1, .15, .2)], .009, 'blackiron', 7, 4)
    for s in sides():
        tube([(s*.3, -.17, .04), (s*.3, -.19, .2), (s*.3, -.2, .34)], [.012, .014, .012], 'brass', 10); ball(.03, (s*.3, -.2, .36), 'brass', seg=18, rows=12); tube([(s*.36, -.2, .035), (s*.3, -.17, .07), (s*.24, -.2, .035)], .011, 'blackiron', 8)
    [blob(rand(.02, .036), (rand(-.28, .28), rand(-.1, .1), rand(.13, .16)), pick('glow#ff5a1a*1.5', 'soil#2a201a', 'glow#ff8a2a*1.6', 'soil#3a3532'), sub=1, n=.25) for _ in range(22)]
    for a, e, z, r in (((-.33, .06), (.3, .04), .2, .05), ((-.3, -.08), (.32, -.05), .19, .047), ((-.25, -.05), (.24, .07), .29, .044)):
        lathe([(0, 0), (r*.95, 0), (r, .01), (r*.96, .3), (r*1.02, .6), (r*.96, .63), (0, .632)], (a[0], a[1], z), 'wood~.8#4a3424', 18, (0, 90, math.degrees(math.atan2(e[1]-a[1], e[0]-a[0]))), flute=(7, .06)); [cyl(r*.82, .004, (q[0]+w*.004*0, q[1], z), 'wood~.3#b88850', axis='x', c=True, seg=16) for q, w in ((a, -1),)]
    [flame(h, r, (x, y, .2)) for x, y, h, r in ((-.17, 0, .34, .07), (-.04, .04, .46, .085), (.09, -.02, .4, .075), (.2, .03, .28, .06))]
    # knitted stockings with ribbed cuffs, heel patches and toys
    for i, (c, d) in enumerate((('#b81f28', '#f0e8dc'), ('#2a6a3a', '#c8202a'), ('#b81f28', '#f0e8dc'))):
        with at(-.52+i*.52, -.4, 1.3, (0, (-3, 2, -1)[i], 0)):
            K = lambda V, N: .0018*np.sin(V[:, 2]*330)+.0035*ripple(V, 16, i)
            sculpt([L([(0, 0, .0), (0, 0, -.12), (.004, 0, -.24)], [.052, .05, .05], c), L([(.0, 0, -.25), (.05, 0, -.285), (.095, 0, -.295)], [.053, .046, .04], c, .03), E((-.018, 0, -.268), (.043, .049, .043), d, .006), E((.112, 0, -.297), (.036, .042, .037), d, .006)], .02, 50, 'knit~.6#ffffff', relief=K)
            for z in (-.08, -.13, -.18):
                torus(.0505, .0055, (0, 0, z), 'knit~.6'+d, seg=26, seg2=5) if i != 1 else [extr(star(5, .012, .005), .002, (.03*q, -.0425, z), 'knit~.6#f0e8dc', b=0) for q in (-1, 1)]
            p = lathe([(.05, -.03), (.063, -.034), (.069, -.02), (.069, .02), (.063, .034), (.05, .03)], m='leaf#fbf8f2', seg=30); fur(.02, n=170, w=.9, lift=.35); torus(.0095, .003, (-.05, 0, .052), 'knit~.6'+d, axis='y', seg=12, seg2=6); rod((-.05, -.03, .062), (-.05, .12, .062), .005, 'brass')
            tube([(.02, 0, .0), (.024, 0, .1), (.012, 0, .128), (-.01, 0, .12), (-.012, 0, .1)], .0085, 'gloss#f4f0ea', 8, 4); [torus(.0088, .003, (.02+.0004*k, 0, .042+.016*k), 'gloss#c8202a', rot=(0, 25, 0), seg=9, seg2=5) for k in range(4)]
            ball(.028, (-.012, .01, .048), 'gloss'+('#3f8fd0', '#e8b830', '#4ab060')[i], seg=16, rows=10)
    # fir garland, bulbs, bows, candles, clock-face wreath
    G = lambda t: (-.96+1.92*t, -.36, 1.445-.11*abs(math.sin(t*math.pi*3))); g0 = np.random.default_rng(3); bough([[np.array(G((i+.5)/64)), np.array(G((i+.5)/64))+g0.normal(0, 1, 3)*[.02, .022, .03]+[(-1)**i*.1, -.015, .0]] for i in range(64) for _ in range(3)], .12, centre=(0, 1.2, 1.2))
    [ball(.0165, (G(t)[0], -.41-.0*i, G(t)[2]-.012), 'glow'+('#ffd060', '#ff5a4a', '#5ac0ff')[i % 3]+'*1.5', seg=12, rows=8) for i, t in enumerate(np.linspace(.03, .97, 14))]; [ball(.024, (G(t)[0], -.415, G(t)[2]-.03), 'gloss#c8202a' if i % 2 else 'gold', seg=16, rows=10) for i, t in enumerate(np.linspace(.07, .93, 13))]; [bow(.15, 'gloss#c8202a', (-.96+.64*i, -.43, 1.45), (80, 0, 0), loops=1) for i in range(4)]
    for x, h in ((-.82, .2), (-.72, .13), (.72, .15), (.82, .22)):
        lathe([(0, 0), (.04, 0), (.042, .008), (.014, .016), (.012, .03), (.03, .04), (.03, .048), (0, .048)], (x, .0, 1.435), 'brass', 24); lathe([(0, 0), (.02, 0), (.02, h-.01), (.022, h), (.012, h-.003), (0, h-.006)], (x, .0, 1.48), 'wax#f0e4cc', 18); flame(.045, .01, (x, 0, 1.475+h))
    c = np.array((0, -.2, 1.98)); W = lambda a, r=.19: c+[r*math.cos(a), 0, r*math.sin(a)]; [torus(.19, .022, tuple(c), 'wood~.8#3a2a1c', axis='y', seg=26, seg2=6)]; bough([[W(i*TAU/46), W(i*TAU/46+.42, .19+r_)+[0, y_, 0]] for i in range(46) for r_, y_ in ((.045, -.03), (-.04, -.035), (.0, -.055))], .09, centre=(0, .3, 1.98)); [ball(.018, tuple(W(a)+[0, -.05, 0]), 'gloss#c8202a', seg=12, rows=8) for a in np.arange(12)*TAU/12+.2]; bow(.24, 'knit~.6#c8202a', tuple(W(-1.57)+[0, -.05, 0]), (85, 0, 0), loops=1)


@asset('play', 'snow-globe-village', XM+' god-game', 'christmas ornament winter')
def _():
    lathe([(0, 0), (.088, 0), (.094, .004), (.095, .012), (.09, .018), (.086, .03), (.083, .042), (.087, .048), (.086, .054), (.08, .058), (.074, .064), (0, .064)], m='mahogany', seg=48); [torus(r, .0018, (0, 0, z), 'gold', seg=48, seg2=6) for r, z in ((.0945, .0085), (.0868, .051))]
    for i in ring(14, .0862):
        with at(0, 0, .027, (0, 5, 90)):
            fir([[(0, 0, -.006), (0, 0, .002)], [(0, 0, 0), (0, 0, .008)]], 9, .006, .0022, seed=i) if False else tube([(-.0095, 0, 0), (-.004, -.0008, .004), (.004, -.0008, -.004), (.0095, 0, 0)], .0011, 'gold', 5, 4)
    with at(0, -.0868, .029, (-6, 0, 0)):
        extr(rrect(.06, .016, .004, 4), .002, m='gold', b=.0006); sign('NOEL', .0085, (0, -.0012, -.0045), 'black', t=.0006)
    ball(.094, (0, 0, .137), 'glass#eef6fa', seg=44, rows=24, lo=-51)
    p = lathe([(0, .016), (.02, .014), (.045, .009), (.066, .004), (.0725, 0), (0, 0)], (0, 0, .064), 'snow', 48, sm=2); p.V[:, 2] += .0025*ripple(p.V, 60, 3)*(p.V[:, 2] > .066)
    def cot(x, y, a, k, wl, ch):
        with at(x, y, .0755, (0, 0, a), k):
            box(.034, .027, .02, m='wood~.12'+wl, b=.0008); [box(.0345, .0275, .0009, (0, 0, .0035+i*.0045), 'wood~.12#5a3a24', b=0) for i in range(4)]; extr([(-.017, 0), (.017, 0), (0, .016)], .0265, (0, 0, .02), 'wood~.12'+wl, b=0)
            for s in sides():
                sheet(lambda u, v: (s*(.0225*(1-u)), (v-.5)*.036, .0185+.0225*u+.0016*math.sin(v*17+s)*(1-u)), 5, 14, 'snow', .0042)
            tube([(0, -.018, .0415), (0, .018, .0415)], .0028, 'snow', 8, 0, flat=.7); [ball(rand(.0012, .002), (s*.0222, -.016+i*.0045, .0175), 'snow', s=(1, 1, 1.8), seg=7, rows=5) for s in sides() for i in range(8)]
            extr(np.vstack([[(-.0035, 0), (.0035, 0)], arc(.0035, 0, 180, 6, 0, .008)]), .0012, (0, -.0139, 0), 'wood#3a2216', b=0); torus(.0022, .0007, (0, -.0148, .0085), 'leaf#2f6a3a', axis='y', seg=10, seg2=5)
            for s in sides():
                box(.0062, .0012, .0068, (s*.0105, -.0139, .0065), 'glow#ffc860*1.7', b=0); [box(.0008, .0008, .0068, (s*.0105, -.0148, .0065), 'white', b=0), box(.0062, .0008, .0008, (s*.0105, -.0148, .0096), 'white', b=0), box(.0074, .002, .0012, (s*.0105, -.0148, .0053), 'snow', b=0)]
            extr(circ(.003, 14, 0, .0265), .001, (0, -.0137, 0), 'glow#ffc860*1.7', b=0); box(.0062, .0062, .017, (.0085, .005, .032), 'wood~.12#8a4030', b=.0005); box(.0074, .0074, .0022, (.0085, .005, .049), 'snow', b=.0008)
    cot(-.018, .012, 14, 1.1, '#b87840', 1); cot(.032, .016, -24, .86, '#a84a3a', 0)
    with at(.002, .04, .0745):
        box(.013, .013, .034, m='wood~.12#a8a096', b=.0006); lathe([(.0105, 0), (.0, .034)], (0, 0, .034), 'snow', 4, (0, 0, 45)); rod((0, 0, .066), (0, 0, .075), .0006, 'gold'); box(.005, .0005, .001, (0, 0, .071), 'gold', b=0); box(.004, .001, .007, (0, -.0066, .021), 'glow#ffc860*1.7', b=0)
    for i, (x, y, h) in enumerate(((.058, -.006, .034), (-.056, -.002, .036), (-.043, -.032, .024), (.028, -.045, .02), (.048, .036, .042), (-.038, .043, .046))):
        z = .069; cyl(.0016, .008, (x, y, z), 'wood~.12#4a3424', seg=7); r = h*.34; Q = []
        for j in range(6):
            zz = z+.005+h*.15*j; rr = r*(1-j/6.4); Q += [[(x, y, zz+rr*.5), (x+rr*.6*math.cos(a), y+rr*.6*math.sin(a), zz+rr*.12), (x+rr*math.cos(a), y+rr*math.sin(a), zz)] for a in np.arange(7)*TAU/7+j*.4]
        fir(Q, 8, h*.09, h*.03, seed=i); [lathe([(r*.8*(1-j/4.2), -.0004), (r*.5*(1-j/4.2), h*.09), (0, h*.17)], (x, y, z+.0065+h*.225*j), 'snow', 9, flute=(4, .12)) for j in range(4)]
    with at(.006, -.036, .073):
        ball(.0058, (0, 0, .0045), 'snow', seg=16, rows=10); ball(.0042, (0, 0, .0125), 'snow', seg=14, rows=9); ball(.0031, (0, 0, .0185), 'snow', seg=14, rows=9); rod((0, -.0028, .0185), (0, -.0068, .018), .0007, 'gloss#f08020', .0001, 6); eyes(.0011, -.0028, .0195, .00045); cyl(.0036, .0005, (0, 0, .0208), 'black', seg=14); cyl(.0024, .0035, (0, 0, .021), 'black', seg=14); torus(.0032, .0008, (0, 0, .0158), 'gloss#c8202a', seg=14, seg2=5); [tube([(s*.0038, 0, .013), (s*.0085, -.001, .0165)], .0004, 'wood~.12#4a3424', 4, 0) for s in sides()]
    with at(-.012, -.032, .072):
        rod((0, 0, 0), (0, 0, .018), .0006, 'black'); box(.003, .003, .004, (0, 0, .018), 'glow#ffd070*2', b=.0004); cyl(.0028, .0014, (0, 0, .022), 'black', r2=.0004, seg=8)
    g = np.random.default_rng(6)
    for i in range(80):
        z = g.uniform(-.055, .085); R_ = math.sqrt(max(0, .086**2-z*z))*math.sqrt(g.uniform(.05, 1)); a = i*2.4; ball(g.uniform(.0007, .0014), (R_*math.cos(a), R_*math.sin(a), .137+z), 'snow', seg=5, rows=4)


@asset('characters', 'elf-toymaker', XM+' '+RPG, 'christmas holiday helper')
def _():
    sk, gr, rd = '#f0bf9c', '#2a7a38', '#b81f28'
    with at(0, 0, 0, s=.64):
        (wr, dr), (wl, dl) = figure(sk, gr, rd, arms=(((-.32, .0, 1.17), (-.13, -.25, 1.1)), ((.32, .0, 1.17), (.13, -.25, 1.1))), legs=(((-.11, -.03, .52), (-.12, .0, .1)), ((.11, .0, .52), (.13, .03, .1))), girth=1.05)
        c, h, ro = (0, -.03, 1.735), .33, (3, 0, 7)
        head(c, h, sk, '#2a7a3a', '#a85a22', ro, nose=.85, jaw=.85, smile=1., ears=0, neck=.05)
        cap_hair(c, h, 'hair#b8641f', 'short', 60, .09, ro, puff=1.02)
        with at(*c, rot=ro):
            for s in sides():
                sculpt([C((s*.118, .005, -.02), (s*.15, .02, .02), .03, .026, sk), L([(s*.14, .015, .01), (s*.2, .035, .055), (s*.25, .05, .1)], [.03, .02, .005], sk, .015), cut(L([(s*.135, -.022, -.005), (s*.18, .005, .03), (s*.21, .02, .062)], [.014, .011, .004]), .012)], .01, 48, 'skin#ffffff', paint=lambda V, N, T: T*(1-.18*np.clip(np.abs(V[:, :1])*5-.9, 0, 1)*[0, .6, .7])); ball(.022, (s*.068, -.113, -.045), 'skin#e8907a', s=(1, .3, .7), seg=12, rows=7) if False else None
            # stocking cap with fur brim, drooping tail and bell
            q = spline([(0, .02, .07), (0, .03, .17), (.04, .05, .27), (.14, .06, .3), (.23, .05, .22), (.25, .04, .12)], 6); tube(q, list(np.interp(np.linspace(0, 1, len(q)), [0, .2, .45, .7, 1], [.137, .115, .072, .042, .02])), 'velvet~.6'+gr, 20, 0); torus(.133, .03, (0, .015, .082), 'cloth~2#f8f4ec', rot=(-6, 0, 0), seg=34, seg2=10); fur(.03, n=420, w=.8, lift=.4); ball(.032, (.252, .04, .09), 'gold', seg=18, rows=12); torus(.0325, .0035, (.252, .04, .09), 'gold', seg=18, seg2=6); [torus(r, .006, tuple(q[i]), 'cloth#f0e8dc', rot=(0, a, 0), seg=22, seg2=6) for i, r, a in ((13, .092, 40), (19, .055, 95))]
        # tunic skirt with zigzag hem, scalloped collar, belt, buttons
        def sk_(u, v):
            a = u*TAU; k = .02*math.cos(a*8)*v; r = .165+.095*v+k*.5; return r*math.sin(a), .01-r*.86*math.cos(a), 1.02-.25*v-.045*abs(((u*10) % 1)*2-1)*v
        p = sheet(sk_, 60, 4, 'velvet~.6'+gr, .012); shade(p, np.clip(.85+.2*np.cos(np.arctan2(p.V[:, 0], p.V[:, 1])*8), .6, 1)[:, None]); tube([sk_(i/80, 1) for i in range(80)], .009, 'cloth#f0e8dc', 6, 0, True); [ball(.014, sk_((i+.5)/10-.05, 1.05), 'gold', seg=10, rows=7) for i in range(10)]
        tube([(.172*math.sin(a), .01-.135*math.cos(a), 1.03) for a in np.arange(36)*TAU/36], .028, 'leather~.5#1c1a1a', 9, 0, True, flat=.3); extr(rrect(.085, .075, .012, 4), .012, (0, -.14, 1.03), 'gold', b=.003, holes=[rrect(.05, .042, .006, 3)]); box(.008, .01, .045, (0, -.147, 1.0), 'gold')
        def col(u, v):
            a = u*TAU; r = .07+v*(.1+.03*math.cos(a*8)); return r*math.sin(a)*1.12, .005-r*math.cos(a)*.95, 1.53-.055*v-.35*max(0, r-.13)
        sheet(col, 48, 3, 'velvet~.6'+rd, .009); [ball(.012, col(i/8, 1.02), 'gold', seg=10, rows=7) for i in range(8)]; [ball(.013, (0, -.133-.004*(i == 1), 1.14+i*.085), 'gold', s=(1, .6, 1), seg=14, rows=9) for i in range(4)]
        for s in sides():
            w, d = (wl, dl) if s > 0 else (wr, dr); M = frame(w-d*.05, d, (0, 0, 1)); S.stack.append(S.stack[-1] @ M); torus(.045, .018, (0, 0, 0), 'cloth~2#f8f4ec', axis='x', seg=22, seg2=9); fur(.024, n=150, w=.8, lift=.4); S.stack.pop(); hand(w, d, (s*.55, -.1, .8) if False else (s*.9, .1, .35), 1.08, sk, (10, 18, 14), s)
            # striped stockings and curled shoes with bells
            x, y = (.125, .025) if s > 0 else (-.118, .0)
            [torus(.062-.0025*k, .0105, (x*(1-.01*k), y-.004*k, .2+.05*k), 'cloth#f0e8dc', seg=22, seg2=6) for k in range(0)]
            sculpt([E((x, y+.03, .045), (.05, .06, .045), gr), L([(x, y, .06), (x*1.1, y-.12, .042), (x*1.25, y-.22, .045), (x*1.3, y-.275, .1), (x*1.28, y-.25, .15), (x*1.27, y-.215, .135)], [.052, .045, .028, .017, .011, .007], gr, .03, 6), C((x, y, .06), (x, y+.005, .17), .053, .058, gr, .02)], .02, 66, 'leather~.5#ffffff', clip=None); lathe([(.055, 0), (.075, -.01), (.09, -.045), (.082, -.045), (.06, -.015)], (x, y+.005, .19), 'velvet~.6'+rd, 30, flute=(8, .1)); ball(.019, (x*1.27, y-.205, .125), 'gold', seg=14, rows=9)
        # wooden toy train held in both hands
        with at(0, -.335, 1.085, (0, 0, 0)):
            box(.2, .085, .022, m='gloss#c89a62', b=.004); cyl(.036, .1, (-.028, 0, .055), 'gloss'+rd, axis='x', seg=26, b=.004); box(.062, .078, .085, (.062, 0, .02), 'gloss#2f6ab0', b=.004); box(.078, .092, .012, (.062, 0, .105), 'gloss#e8b030', b=.004); [box(.03, .08, .032, (.062, 0, .062), 'black', b=0)]; lathe([(.011, 0), (.012, .03), (.019, .048), (.015, .05), (0, .046)], (-.052, 0, .086), 'gloss#e8b030', 18); ball(.012, (-.012, 0, .092), 'gold', seg=12, rows=8); [cyl(.021, .012, (x, s*.047, .008), 'gloss#e8b030', axis='y', seg=20) for x in (-.06, -.01, .06) for s in sides()]; [cyl(.007, .016, (x, s*.049, .008), 'gloss'+rd, axis='y', seg=12) for x in (-.06, -.01, .06) for s in sides()]


@asset('play', 'sled-wooden-toboggan', XM+' skate-and-extreme-sports', 'winter snow')
def _():
    w = 'wood~.8#c08a50'
    for s in sides():
        q = spline([(.6, .11), (.57, .045), (.45, .032), (0, .03), (-.4, .032), (-.56, .07), (-.66, .17), (-.645, .27), (-.56, .3)], 6); tube([(s*.205, y, z) for y, z in q], .017, w, 10, 0); tube([(s*.205, y, z-.0165 if i < len(q)*.75 else z) for i, (y, z) in enumerate(q[2:-10])], .009, 'steel', 8, 0, flat=1.5)
        for y in (-.32, .08, .46):
            tube([(s*.205, y, .04), (s*.195, y, .12), (s*.17, y, .195)], [.016, .013, .016], w, 10, 3); [cord([(s*(.2-.02*k)+.018*math.cos(a), y+.018*math.sin(a), z) for a in np.arange(10)*TAU/10], .004, 'leather~.2#5a3420', closed=True, sm=0, seg=5) for k, z in ((0, .055), (1, .178))]
        beam((s*.198, -.3, .07), (s*.18, .06, .18), .014, .014, 'steel')
    for y in (-.32, .08, .46):
        tube([(-.215, y, .19), (0, y, .205), (.215, y, .19)], .018, w, 10, 3)
    # steam-bent slats with a curled nose, bolted at every cross-bar
    for i in range(6):
        x = -.182+i*.073; L_ = rand(-.012, .012); p = sheet(lambda u, v: (x+(v-.5)*.066, .62+L_-1.17*u-(.06*max(0, u-.85)/.15), .222+.09*max(0, (u-.82)/.18)**2+.002*math.sin(u*9+i)), 22, 1, 'wood~.8'+('#c89458', '#b88448', '#d0a068')[i % 3], .013); [bolt((x, y, .229), .0065, 'z', 'brass') for y in (-.32, .08, .46)]
    rod((-.235, -.585, .3), (.235, -.585, .3), .015, w); [ball(.019, (s*.24, -.585, .3), 'brass', seg=16, rows=10) for s in sides()]; cord([(-.2, -.6, .3), (-.13, -.85, .12), (-.05, -.98, .02), (.05, -.97, .02), (.13, -.83, .12), (.2, -.6, .3)], .009); [cord([(s*.2, -.585+.02*math.cos(a), .3+.02*math.sin(a)) for a in np.arange(8)*TAU/8], .0075, closed=True, sm=0, seg=6) for s in sides()]
    # buttoned tartan cushion and a folded scarf
    f = lambda u, v: ((u-.5)*.42, .31+(v-.5)*.36, .23+.052*(math.sin(math.pi*u)*math.sin(math.pi*v))**.22-.014*sum(math.exp(-((u-a)**2+(v-b)**2)/.004) for a in (.27, .73) for b in (.27, .73)))
    p = sheet(f, 44, 38, 'cloth~.5#ffffff', .012); u, v = (p.V[:, 0]/.42+.5), ((p.V[:, 1]-.31)/.36+.5); pt = lambda t: np.maximum(np.abs(((t*3) % 1)-.5) < .15, 0); a, b = pt(u), pt(v*.9); T = np.outer(np.ones(len(u)), lin('#b01c24'))*(1-.55*(a[:, None]+b[:, None])/2*1.2); ln = (np.abs(((u*3+.5) % 1)-.5) < .035) | (np.abs(((v*2.7+.5) % 1)-.5) < .035); T[ln] = lin('#e8c860'); shade(p, np.clip(T, 0, 1)); [ball(.0085, f(a, b), 'gold', s=(1, 1, .5), seg=10, rows=6) for a in (.27, .73) for b in (.27, .73)]; cord([(.212*math.copysign(abs(math.cos(t))**.25, math.cos(t)), .31+.183*math.copysign(abs(math.sin(t))**.25, math.sin(t)), .234) for t in np.arange(40)*TAU/40], .006, 'cloth~.3#e8dcc0', closed=True, sm=1, seg=6)
    with at(0, .0, .2285):
        sign('RUSH', .07, (0, -.0, .0), 'paint#a81c24', (-90, 0, 0), t=.0016, serif=True) if False else None
    for s in sides():
        with at(s*.206, .15, .03):
            pass
    [box(.45, .02, .004, (0, -.32+.0*i, .2355), 'steel', b=.001) for i in range(1)]


@asset('play', 'ice-skates-pair', XM+' skate-and-extreme-sports', 'winter sport rink')
def _():
    for s in sides():
        with at(s*.1, s*.03, .0, (0, 0, s*10)):
            P = [L([(0, .062, .125), (0, .058, .19), (0, .066, .27), (0, .068, .3)], [.042, .04, .05, .054], '#ffffff'), E((0, .072, .1), (.036, .042, .04), '#ffffff', .02), L([(0, .04, .112), (0, -.03, .11), (0, -.09, .094)], [.04, .037, .036], '#ffffff', .03), E((0, -.115, .09), (.038, .045, .028), '#ffffff', .025), cut(E((0, .068, .36), (.047, .047, .07)), .006), cut(B((0, 0, .02), (.3, .5, .09), .001), .003)]
            sculpt(P, .03, 110, 'gloss#f6f3ec', relief=lambda V, N: .0016*ripple(V, 34, 6, (.4, 1, 1))*np.exp(-((V[:, 2]-.165)/.04)**2)-.0014*np.exp(-((V[:, 1]+.075)/.0022)**2)*(V[:, 2] < .14))
            # tongue, eyelets, crossed laces and bow
            cy = lambda z: float(np.interp(z, [.14, .17, .2, .25, .3], [-.05, .006, .0165, .0155, .013])); ey = lambda q, i: np.array((q*(.021+.0006*i), cy(.147+.025*i)-.003, .147+.025*i))
            sheet(lambda u, v: ((u-.5)*.036*(1+.25*v), cy(.142+.19*v)-.0015-.004*math.sin(math.pi*u)-.016*max(0, v-.8)/.2, .142+.19*v), 6, 10, 'leather~.15#e4dccc', .004)
            for i in range(6):
                for q in sides():
                    torus(.0036, .0013, tuple(ey(q, i)), 'brass', rot=(65, 0, q*35), seg=12, seg2=6); i < 5 and tube([ey(q, i), (ey(q, i)+ey(-q, i+1))/2+[0, -.0075-.001*q, 0], ey(-q, i+1)], .0021, 'cloth~.2#c8202a', 6, 4)
            for q in sides():
                tube([(0, .001, .278), (q*.03, -.013, .296), (q*.044, -.01, .28), (q*.03, -.012, .266), (0, .0, .277)], .0024, 'cloth~.2#c8202a', 6, 5); tube([(0, .0, .278), (q*.014, -.012, .25), (q*.02, -.018, .215)], .0022, 'cloth~.2#c8202a', 6, 5); cyl(.003, .009, (q*.02, -.018, .207), 'brass', seg=9)
            ball(.006, (0, -.002, .278), 'cloth~.2#c8202a', seg=10, rows=7); torus(.0545, .0125, (0, .068, .3), 'leaf#fbf8f2', seg=36, seg2=10); fur(.02, lambda P: np.stack([0*P[:, 0], 0*P[:, 0], -1+0*P[:, 0]], 1), n=420, w=.8, lift=.6)
            for q in sides():   # stitched counter and quarter seams
                [box(.0008, .0032, .0009, (q*(.0372+.0045*math.sin(t*3)), .075-.1*t, .132+.022*math.sin(t*2.6)), 'gloss#c8bca0', (rand(-12, 12), 0, 0), b=0, c=True) for t in np.linspace(0, 1, 16)]
            # stacked heel and sole, plates, hollow-ground blade with toe picks
            o = spline([(-.03, .115), (.03, .115), (.036, .06), (.03, .0), (.039, -.08), (.03, -.145), (0, -.164), (-.03, -.145), (-.039, -.08), (-.03, .0), (-.036, .06)], 4, True); extr(o, .0085, (0, 0, .057), 'wood~.3#6a4228', 'xy', b=.002); extr(o*1.03, .003, (0, 0, .0545), 'gloss#1c1614', 'xy', b=0); extr(rrect(.058, .062, .014, 4, 0, .082), .021, (0, 0, .034), 'wood~.3#6a4228', 'xy', b=.002)
            for y, l, z in ((.082, .05, .031), (-.085, .07, .0515)):
                extr(rrect(.05, l, .012, 4, 0, y), .003, (0, 0, z), 'chrome', 'xy', b=.0008); [ball(.0032, (q*.017, y+t*l*.34, z), 'chrome', s=(1, 1, .5), seg=8, rows=5) for q in sides() for t in sides()]
            B0 = [(.155, .004), (.158, .014), (.15, .022), (.11, .024), (.1, .034), (.065, .034), (.055, .024), (-.045, .024), (-.06, .036), (-.07, .053), (-.1, .053), (-.115, .036), (-.15, .034), (-.178, .036), (-.184, .026), (-.179, .022), (-.18, .016), (-.174, .013), (-.173, .007), (-.166, .005), (-.14, .001), (-.05, 0), (.06, 0), (.13, .001)]
            extr(B0, .0042, m='chrome', plane='yz', b=.0009, holes=[rrect(.05, .009, .004, 3, .02, .0165)] if False else ())
    with at(.0, .19, 0):
        pass


@asset('play', 'nutcracker-soldier', XM, 'christmas toy wooden')
def _():
    r, b, g, w, sk = 'gloss#b81c26', 'gloss#1c3a80', 'gold', 'gloss#f2eee4', 'gloss#f0c09a'
    lathe([(0, 0), (.098, 0), (.1, .004), (.1, .014), (.094, .02), (.088, .022), (.088, .03), (0, .031)], m='gloss#235c32', seg=48); torus(.0945, .0025, (0, 0, .0205), g, seg=48, seg2=7)
    for s in sides():
        lathe([(0, 0), (.029, 0), (.03, .01), (.026, .03), (.0275, .068), (.032, .075), (.0315, .079), (.0255, .081), (.0265, .14), (.0245, .165), (0, .166)], (s*.036, .004, .031), 'gloss#17181c', 30); lathe([(.0258, .082), (.0268, .083), (.0275, .13), (.0255, .167), (0, .167)], (s*.036, .004, .031), w, 30); ball(.03, (s*.037, -.022, .034), 'gloss#17181c', s=(.95, 1.45, .75), seg=24, rows=12, lo=0); box(.004, .003, .085, (s*.063, .004, .112), g, b=0); ball(.006, (s*.036, -.0285, .1), g, seg=10, rows=7)
        with node(f'arm_{"l" if s > 0 else "r"}', s*.093, 0, .405, (0, s*-4, 0)):
            lathe([(0, .022), (.014, .02), (.024, .008), (.0255, -.01), (.022, -.05), (.0235, -.068), (.02, -.075), (.0205, -.115), (.0245, -.118), (.0265, -.14), (.0205, -.143), (0, -.143)], m=r, seg=28); [torus(q, .0022, (0, 0, z), g, seg=26, seg2=6) for q, z in ((.0252, -.119), (.0268, -.139))]; ball(.0185, (0, -.003, -.157), w, s=(.9, 1.05, 1.1), seg=20, rows=13); tube([(s*-.013, -.012, -.15), (s*-.016, -.021, -.163)], .006, w, 9, 3)
            lathe([(0, .029), (.026, .024), (.036, .012), (.037, .006), (0, .006)], m=g, seg=30); [tube([(.0345*math.cos(a), .0345*math.sin(a), .008), (.037*math.cos(a), .037*math.sin(a), -.006), (.0355*math.cos(a), .0355*math.sin(a), -.018)], .0021, g, 5, 2) for a in np.arange(16)*TAU/16]
    # turned body, tail coat, braid frogging, belt and buckle
    lathe([(0, .19), (.066, .19), (.068, .194), (.0635, .215), (.055, .24), (.058, .262), (.068, .32), (.0735, .375), (.069, .41), (.05, .432), (.036, .44), (.036, .455), (0, .456)], m=r, seg=48, sm=2); lathe([(.0555, .23), (.0585, .231), (.0585, .249), (.0565, .25)], m=w, seg=44); extr(rrect(.032, .026, .004, 3), .006, (0, -.0605, .24), g, b=.0015, holes=[rrect(.018, .013, .002, 2)]); lathe([(.037, .432), (.044, .433), (.043, .452), (.037, .455)], m=b, seg=36); [torus(q, .002, (0, 0, z), g, seg=44, seg2=6) for q, z in ((.0672, .195), (.0438, .452), (.044, .434))]
    for i in range(4):
        z = .278+i*.034; R_ = float(np.interp(z, [.262, .32, .375, .41], [.058, .068, .0735, .069]))+.0012; P = lambda x: (x, -math.sqrt(max(1e-6, R_**2-x*x)), z+.006*abs(x)/.03); tube([P(x) for x in np.linspace(-.036, .036, 11)], .0023, g, 6, 0); [(ball(.0056, P(s*.036), g, s=(1, .7, 1), seg=12, rows=8), torus(.0062, .0014, P(s*.0215), g, axis='y', seg=12, seg2=5)) for s in sides()]
    tube([(.052, -.045, .418), (.0, -.073, .34), (-.05, -.036, .262)], .0085, w, 8, 5, flat=.25)
    # block head with painted face, working jaw, sheepskin beard and hair
    lathe([(0, .452), (.044, .452), (.0495, .458), (.051, .5), (.0505, .55), (.046, .556), (0, .556)], m=sk, seg=44)
    with node('jaw', 0, 0, .485):
        extr(rrect(.036, .05, .005, 4, 0, -.0265), .012, (0, -.0465, 0), sk, b=.003); box(.029, .006, .009, (0, -.0515, -.0065), w, b=.0008); [box(.0008, .0008, .009, (-.0112+i*.0056, -.0548, -.0065), 'black', b=0) for i in range(5)]
    box(.034, .003, .0085, (0, -.0508, .4885), w, b=.0006); [box(.0008, .0008, .0085, (-.0112+i*.0056, -.0526, .4885), 'black', b=0) for i in range(5)]; box(.037, .002, .0032, (0, -.0502, .4838), 'black', b=0); [box(.0022, .004, .05, (s*.0195, -.0465, .455), 'black', b=0) for s in sides()]
    sculpt([C((0, -.05, .528), (0, -.0615, .515), .0045, .0085, '#f0b48c'), E((.0068, -.055, .514), (.005, .0055, .0045), '#f0b48c', .003), E((-.0068, -.055, .514), (.005, .0055, .0045), '#f0b48c', .003)], .004, 30, 'gloss#ffffff')
    for s in sides():
        ball(.0088, (s*.0195, -.0445, .529), 'white', s=(1, .45, .95), seg=20, rows=12); ball(.0052, (s*.0195, -.0482, .529), 'gloss#2f6ab0', s=(1, .35, 1), seg=16, rows=9); ball(.0028, (s*.0195, -.0498, .529), 'black', s=(1, .35, 1), seg=12, rows=7); tube([(s*.0095, -.05, .5405), (s*.02, -.0485, .545), (s*.031, -.0415, .541)], [.0016, .0026, .0008], 'black', 6, 4); ball(.0085, (s*.033, -.037, .508), 'gloss#e88a78', s=(1, .25, 1), rot=(0, 0, s*42), seg=16, rows=8)
        tube([(s*.002, -.054, .5015), (s*.016, -.0545, .4985), (s*.03, -.0455, .5025), (s*.036, -.039, .511)], [.0038, .0046, .0032, .0006], 'black', 8, 4)
    H = lambda V, N: .0022*ripple(V, 90, 2, (1, 1, .25)); [sculpt([L(q, rr, '#f4f0e8')], .01, 52, 'hair#ffffff', relief=H) for q, rr in (([(0, -.05, .47), (0, -.056, .44), (0, -.052, .405)], [.021, .02, .004]),)]; fur(.016, n=260, w=.6, lift=.16)
    sculpt([L([(.05*math.cos(a), .004+.05*math.sin(a), .507-.012*math.sin(a)) for a in np.linspace(-.25, math.pi+.25, 9)], [.015], '#f4f0e8', sm=3), L([(.047*math.cos(a), .006+.047*math.sin(a), .475-.008*math.sin(a)) for a in np.linspace(.05, math.pi-.05, 8)], [.015], '#f4f0e8', .008, sm=3)], .01, 62, 'hair#ffffff', relief=H); fur(.013, n=320, w=.7, lift=.35)
    # tall shako: badge, cords, peak, plume
    lathe([(.0525, .55), (.054, .552), (.0535, .565), (.057, .62), (.0635, .668), (.0635, .676), (.055, .679), (0, .677)], m=b, seg=48); [torus(q, .0026, (0, 0, z), g, seg=48, seg2=7) for q, z in ((.0548, .555), (.0635, .672))]; sheet(lambda u, v: ((.053+.021*v)*math.sin((u-.5)*2.3), -(.053+.021*v)*math.cos((u-.5)*2.3), .556-.011*v-.004*math.cos((u-.5)*2.3)*v), 18, 3, 'gloss#17181c', .0028)
    extr(star(8, .021, .0125), .004, (0, -.0585, .612), g, b=.001); extr(circ(.009, 20), .004, (0, -.0625, .612), r, b=.001); [tube([(s*.052, -.027, .655), (s*.034, -.056, .628), (s*.012, -.0635, .634)] if False else [(-.056, -.02, .652), (-.03, -.056, .632-.008*(s > 0)), (.0, -.066, .628-.012*(s > 0)), (.03, -.056, .632-.008*(s > 0)), (.056, -.02, .652)], .0018, g, 6, 6) for s in sides()]
    lathe([(0, 0), (.006, 0), (.0085, .008), (.006, .012), (0, .012)], (0, -.045, .674), g, 16); Q = spline([(0, -.045, .684), (0, -.047, .72), (0, -.038, .75), (0, -.02, .762)], 5); fir([Q[i:i+3] for i in range(0, len(Q)-2)], 26, .022, .0045, ('#8a1018', '#e84a42'), 5, tip=.9, splay=.9)
    # sabre
    with at(-.105, -.035, .235, (6, 0, 0)):
        loft([[(-.0014*k, -.0055*k+c, z), (0, .0055*k+c, z), (.0014*k, -.0055*k+c, z)] for z, k, c in ((.03, 1, 0), (.12, 1, -.002), (.2, .95, -.008), (.255, .7, -.016), (.278, .1, -.022))], 'steel', soft=20); lathe([(0, -.03), (.006, -.03), (.0072, -.024), (.005, .02), (0, .02)], m='gloss#17181c', seg=14, flute=(7, .05)); extr(rrect(.012, .032, .005, 4), .003, (0, 0, .025), g, 'xy', b=.001); tube([(0, -.014, .026), (0, -.02, 0), (0, -.005, -.03)], .0018, g, 6, 5)


@asset('food', 'gingerbread-house', XM+' cooking-and-time-management', 'christmas candy sweet')
def _():
    g, d, ic = 'food~.6#b06a34', 'food~.6#8a4c22', 'gloss#fbfaf4'
    C_ = ('#d8283e', '#3fae52', '#f0c020', '#3a8fd8', '#e870b0')
    p = extr(spline([(.24*math.cos(a)*(1+.05*math.sin(3*a)), .21*math.sin(a)*(1+.04*math.cos(5*a))) for a in np.arange(14)*TAU/14], 4, True), .016, m='snow', plane='xy', b=.006)
    hull([(x*.12, y*.1, z) for x in sides() for y in sides() for z in (.014, .145)]+[(x*.0, y*.1, .275) for x in (1,) for y in sides()], g, soft=20) if False else None
    [extr([(-.12, .014), (.12, .014), (.12, .145), (0, .272), (-.12, .145)], .014, (0, s*.096, 0), g, b=.004) for s in sides()]; [box(.014, .182, .133, (s*.112, 0, .014), g, b=.003) for s in sides()]
    def drip(P, up=(0, 0, -1), n=1.):
        P = np.array(P, float); tube(P, .0062, ic, 9, 0); l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]; k = int(l[-1]/.0125*n)
        for i in range(k):
            q = np.array([np.interp(l[-1]*(i+.5)/k, l, P[:, j]) for j in range(3)]); h = .007+.016*abs(math.sin(i*2.3)); tube([q, q+np.array(up)*h*.6, q+np.array(up)*h], [.0048, .0042, .0026], ic, 7, 0)
    # biscuit roof tiles, overlapped in courses, icing under every edge
    for s in sides():
        with at(s*.0, 0, .283, (0, s*46.6, 0)):
            box(.2, .245, .01, (s*.098, 0, -.012), d, b=.003)
            for j in range(5):
                for i in range(7 if j % 2 else 6):
                    y = -.105+i*(.21/5)-(.021 if j % 2 else 0); y = max(-.112, min(.112, y)); extr(np.vstack([arc(.0195, 180, 360, 9, 0, -.012), [(.0195, .024), (-.0195, .024)]]), .007, (s*(.178-j*.037), y, -.002+.0035*(j % 1)), 'food~.4'+('#c07a40', '#a8622e', '#b87238')[(i+j) % 3], 'xy', b=.002, rot=(0, s*-5, s*90))
            for i in range(10):
                t, y = .03+.036*(i % 5), -.095+.021*i; lathe([(0, .0085), (.005, .0075), (.0088, .003), (.009, 0), (0, 0)], (s*t, y*1.05, .0065), 'gloss'+C_[(i*3) % 5], 16)
        drip([(s*.143, y, .143) for y in np.linspace(-.124, .124, 12)]); [drip([(s*(.143-.143*t), q*.1235, .144+.143*t) for t in np.linspace(0, .97, 10)]) for q in sides()]
        [tube([(s*.119, q*.1, .016), (s*.119, q*.1, .14)], .0062, ic, 9, 0) for q in sides()]
        [lathe([(0, .006), (.004, .005), (.0062, .002), (.0062, 0), (0, 0)], (s*.119, -.075+.03*i, .034+.03*(i % 2)), 'gloss'+C_[i % 5], 14, (0, s*90, 0)) for i in range(6)]
    tube([(0, y, .291+.0025*math.sin(y*160)) for y in np.linspace(-.128, .128, 40)], .0105, ic, 10, 0); [ball(.0085, (0, -.115+i*.0329, .304), 'gloss'+C_[i % 5], s=(1, 1, .85), seg=14, rows=9) for i in range(8)]
    F_ = -.1035
    # arched door, lattice windows of sugar glass, heart, gum drops
    o = np.vstack([[(-.027, 0), (.027, 0)], arc(.027, 0, 180, 12, 0, .055)]); extr(o, .008, (0, F_-.003, .015), 'food~.4#6a3418', b=.002); tube([(x, F_-.005, z+.015) for x, z in np.vstack([[(-.03, 0)], arc(.03, 180, 0, 14, 0, .055), [(.03, 0)]])], .0045, ic, 8, 0); [box(.0016, .0014, .06, (x, F_-.0072, .02), 'food~.4#4a220f', b=0) for x in (-.013, 0, .013)]; ball(.0046, (.017, F_-.009, .048), 'gold', seg=12, rows=8)
    for s in sides():
        x, z = s*.074, .083; box(.044, .006, .044, (x, F_-.001, z-.022), 'glow#ffcf70*.75', b=0); [tube([(x+a*.022, F_-.005, z+b*.022), (x+c*.022, F_-.005, z+e*.022)], .0036, ic, 8, 0) for a, b, c, e in ((-1, -1, 1, -1), (1, -1, 1, 1), (1, 1, -1, 1), (-1, 1, -1, -1))]; [tube([(x+a*.022, F_-.0048, z-.02), (x+b*.022, F_-.0048, z+.02)], .0018, ic, 6, 0) for a, b in ((-1, 1), (1, -1))]; [lathe([(0, .012), (.005, .009), (.0078, 0), (0, 0)], (x-.015+.015*k, F_-.006, z-.034), 'sugar'+C_[k] if False else 'gloss'+C_[k+1], 12) for k in range(3)]
    h = [(.021*math.sin(t)**3*1.0, .0175*math.cos(t)-.0065*math.cos(2*t)-.0026*math.cos(3*t)) for t in np.arange(28)*TAU/28]; extr(np.array(h)[::-1], .006, (0, F_-.003, .195), 'gloss#d8283e', b=.002); tube([(x*1.22, F_-.004, z*1.22+.195) for x, z in h], .0024, ic, 6, 0, True); [ball(.0032, (x, F_-.004, z), ic, seg=8, rows=6) for x, z in ((-.05, .15), (.05, .15), (-.035, .172), (.035, .172), (0, .24), (0, .158), (-.02, .128), (.02, .128))]
    # chimney, candy canes, lollipops, path, fence of pretzel sticks, sugared trees
    box(.036, .036, .075, (.062, .04, .22), g, b=.003); [box(.0365, .0365, .0014, (.062, .04, .238+.014*i), ic, b=0) for i in range(4)]; tube([(.062+.019*math.copysign(abs(math.cos(a))**.4, math.cos(a)), .04+.019*math.copysign(abs(math.sin(a))**.4, math.sin(a)), .296) for a in np.arange(20)*TAU/20], .0065, ic, 8, 0, True); box(.034, .034, .003, (.062, .04, .294), 'food#3a1c0e', b=0)
    for s in sides():
        with at(s*.043, -.122, .015, (0, 0, 0 if s < 0 else 180)):
            q = spline([(0, 0, 0), (0, 0, .066), (.006, 0, .08), (.017, 0, .083), (.025, 0, .074), (.025, 0, .064)], 4); tube(q, .0046, ic, 10, 0); [torus(.0047, .0016, tuple(p), 'gloss#d8283e', rot=(28, math.degrees(math.atan2(t[0], t[2])), 0), seg=11, seg2=5) for p, t in zip(q[::2], np.gradient(q, axis=0)[::2])]
        with at(s*.165, -.115, .012):
            rod((0, 0, 0), (0, 0, .062), .0028, ic); cyl(.023, .009, (0, 0, .078), 'gloss'+C_[0 if s > 0 else 3], axis='y', c=True, seg=30, b=.003); tube([(.021*(1-t/15)*math.cos(t), -.0052, .078+.021*(1-t/15)*math.sin(t)) for t in np.linspace(0, 14, 50)], .0018, ic, 6, 0)
        for i, (x, y, h) in enumerate(((.175, .06, .1), (.2, -.03, .07))):
            [lathe([(0, 0), (.42*h*(1-.2*k), 0), (.44*h*(1-.2*k), .03*h), (.1*h, .3*h), (0, .3*h)], (s*x, y, .012+h*.21*k), 'gloss'+('#3f9a4a', '#358a42')[k % 2], 22, flute=(9, .1)) for k in range(4)]; [ball(.0034, (s*x+.36*h*(1-.2*k)*math.cos(a), y+.36*h*(1-.2*k)*math.sin(a), .012+h*(.21*k+.08)), ic if (k+q) % 2 else 'gloss#d8283e', seg=8, rows=5) for k in range(4) for q, a in enumerate(np.arange(5)*TAU/5+k)]
    [lathe([(0, .005), (.006, .0045), (.0105, 0), (0, 0)], (.011*(-1)**i, -.12-.0135*i, .0155), 'gloss'+C_[i % 5], 16) for i in range(6)]
