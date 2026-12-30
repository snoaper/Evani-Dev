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
    b, k = 'wood#6a8a94', 'oak'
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
            sculpt(P, .02, 100, 'plastic#ffffff', relief=fold, paint=lambda V, N, T: T*(np.clip(.55+.5*np.minimum(V[:, 2]/.09, 1)+.12*ripple(V, 25, 5), .5, 1.05)[:, None]))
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
    cap_hair((0, -.02, 1.675), .235, 'hair#1c1410', 'long', 46, .2, (2, 0, 6), puff=1.03)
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
    p = sheet(skirt, 56, 9, 'cloth'+ct, .012); shade(p, np.clip(.8+.35*np.sin(np.arctan2(p.V[:, 0], -p.V[:, 1])*7+2)*np.clip((1.06-p.V[:, 2])/.6, 0, 1), .55, 1)[:, None])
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
    tube([(-.165, .0, 1.05), (-.1, -.118, 1.17), (.05, -.142, 1.33), (.15, -.06, 1.46), (.12, .1, 1.42), (-.05, .14, 1.2)], .02, 'leather~.5#3a2418', 8, 5, flat=.28); box(.055, .012, .05, (-.03, -.142, 1.235), 'brass', (0, -45, 0), b=.004)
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
    lathe([(0, .055), (.03, .052), (.038, .035), (.041, -.02), (0, -.02)], m='leather~.4#2a1a12', seg=24, axis='x'); [torus(r, .0035, (x, 0, 0), 'brass', axis='x', seg=24, seg2=7) for r, x in ((.0385, .03), (.041, -.005))]; tube([(.045, 0, 0), (.1, 0, 0), (.125, 0, .012), (.15, 0, .045), (.13, 0, .08), (.095, 0, .075), (.085, 0, .052)], [.0085, .0085, .008, .0075, .006, .004, .0008], 'steel', 11, 5); S.stack.pop()
    # tricorn with braid, badge and plume
    with at(0, -.018, 1.748, (-5, 3, 6)):
        lathe([(.088, 0), (.09, .03), (.08, .07), (.05, .088), (0, .09)], m='cloth~.5#1c1a1e', seg=36, sm=3)
        def br(u, v, o=0.):
            a = u*TAU
            q = .5+.5*math.cos(3*a+math.pi)  # 1 at the turned-up sides
            r = .09+v*(.105-.06*q)
            return (r+o)*math.sin(a)*(1+.05*v), -(r*1.08+o)*math.cos(a), .004+.105*v*q**.8+.012*v*(1-q)
        sheet(br, 54, 5, 'cloth~.5#1c1a1e', .007); tube([br(u, 1) for u in np.arange(72)/72], .0055, tr, 7, 0, True); torus(.0905, .006, (0, 0, .012), 'leather~.4#4a2a1a', seg=40, seg2=7)
        with at(0, -.112, .05, (-14, 0, 0)):
            sculpt([E((0, 0, .012), (.016, .012, .015), '#ece4d0'), E((0, -.002, -.004), (.0095, .009, .008), '#ece4d0', .004)]+mir(cut(E((.0062, -.011, .011), (.0044, .006, .0048)), .001))+[cut(E((0, -.012, .003), (.0018, .004, .0028)), .001)], .004, 40, 'bone#ffffff'); [(rod((-s*.03, .0, -.022), (s*.03, 0, .004), .0032, 'bone', seg=8), [ball(.0048, (q*s*.031, t*.0015, (-.022 if q < 0 else .004)), 'bone', seg=8, rows=6) for q in sides() for t in sides()]) for s in sides()]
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
    p = sheet(lambda u, v: ((4.9+.0)*ang(u*TAU)*(.7+.3*v)*math.cos(u*TAU), -.15+4.55*ang(u*TAU)*(.7+.3*v)*math.sin(u*TAU), .0+.012*math.sin(u*TAU*20+v*9)), 110, 8, 'liquid#ffffff', 0); r = np.hypot(p.V[:, 0]/4.9, (p.V[:, 1]+.15)/4.55); k = np.clip((r-.72)/.25, 0, 1)[:, None]; shade(p, lin('#7ad0c8')*(1-k)+lin('#1f7aa0')*k)
    for q, w in ((.985, .05), (1.06, .03)):
        tube([(3.95*q*ang(a)*math.cos(a), -.15+3.95*q*.92*ang(a)*math.sin(a), .015+.01*math.sin(a*13)) for a in np.arange(80)*TAU/80], [w*(.6+.4*abs(math.sin(i*1.7))) for i in range(80)], 'snow', 6, 0, True, flat=.35)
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
            lathe([(.0531, 0), (.0533, .001), (.0533, .069), (.0531, .07)], (0, 0, .055), 'paper#e0cc9a', 40)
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
        with at(0, -.0, 0):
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
    with at(0, 0, .42, (4, 16, 12)):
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
    w, st = 'wood#c8a070', 'paint#5a6a74'
    for s in sides():
        tube([(s*.27, .18, 0), (s*.27, .18, .68)], .014, st, 8, 0); tube([(s*.27, -.18, 0), (s*.27, -.18, .68)], .014, st, 8, 0); rod((s*.27, -.18, .12), (s*.27, .18, .12), .012, st)
        tube([(s*.17, -.42, 0), (s*.17, -.42, .4), (s*.17, -.8, .42), (s*.17, -.88, .8)], .012, st, 8, 3); rod((s*.17, -.78, 0), (s*.17, -.76, .42), .012, st)
    box(.64, .44, .025, (0, 0, .7), w, b=.008); box(.56, .36, .015, (0, 0, .56), st); box(.38, .38, .02, (0, -.61, .42), w, b=.008); box(.38, .02, .16, (0, -.865, .64), w, (6, 0, 0), b=.008)
    box(.2, .27, .02, (-.05, 0, .726), 'paper#3f7fc0', (0, 0, 8), b=.002); box(.195, .265, .014, (-.05, 0, .729), 'white', (0, 0, 8), b=0); rod((.15, -.1, .73), (.18, .07, .73), .004, 'gloss#f0b820', seg=6); [box(.2, .15, .025, (.02, .02, .578+i*.026), 'paper'+c, (0, 0, i*6)) for i, c in enumerate(('#c84a3a', '#4a9a5a'))]


@asset('home', 'blackboard-classroom', SC, 'school chalk teacher')
def _():
    for s in sides():
        box(.07, .07, 1.95, (s*1.1, 0, .06), 'oak'); box(.09, .6, .07, (s*1.1, 0, 0), 'oak')
    box(2.1, .04, 1.1, (0, 0, .8), 'stone#2f4a3c', b=0); [box(2.24, .06, .07, (0, 0, z), 'oak') for z in (.74, 1.89)]; box(1.9, .1, .025, (0, -.06, .77), 'oak')
    Y = -.022
    text('A B C', .2, (-.55, Y, 1.55), 'white', t=.004); text('1 2 3', .18, (-.55, Y, 1.15), 'paint#f4e08a', t=.004)
    torus(.16, .006, (.5, Y, 1.5), 'white', axis='y', seg=28, seg2=4); tube([(.3, Y, 1.0), (.7, Y, 1.0), (.3, Y, 1.28), (.3, Y, 1.0)], .006, 'paint#8ac8f0', 4, 0); [rod((.5, Y, 1.5), (.5+.16*math.cos(a), Y, 1.5+.16*math.sin(a)), .005, 'white', seg=4) for a in (1.57, 3.6, 5.7)]
    [cyl(.008, .06, (-.3+i*.1, -.07, .803), m, axis='x', seg=8) for i, m in enumerate(('white', 'paint#f4e08a', 'paint#f0a0b0'))]; box(.14, .05, .035, (.4, -.065, .795), 'cloth#6a5a4a')


@asset('home', 'globe-desk-world', SC+' grand-strategy', 'earth geography map')
def _():
    lathe([(0, 0), (.1, 0), (.095, .015), (.03, .03), (.018, .06), (0, .06)], m='mahogany', seg=30); tube([(0+.165*math.sin(t), 0, .235-.165*math.cos(t)) for t in np.linspace(-.35, math.pi-.35, 20)], .006, 'brass', 8, 0, flat=1.5)
    with node('globe', 0, 0, .235, (0, 20, 0)):
        rod((0, 0, -.165), (0, 0, .165), .004, 'brass'); R = .15
        ball(R, m='gloss#2f78b0', seg=36, rows=22)
        for k, (lon, lat, w, h, seed) in enumerate(((-100, 45, 34, 20, 1), (-60, -15, 17, 26, 2), (20, 5, 20, 32, 3), (15, 50, 20, 11, 4), (85, 50, 48, 22, 5), (80, 20, 11, 13, 6), (135, -25, 19, 13, 7), (-42, 72, 13, 9, 8))):
            n = 22
            pts = []
            for q, fr in enumerate((0, .2, .4, .6, .8, .93, 1.0)):
                for i in range(n):
                    t = i*TAU/n
                    j = 1+.16*math.sin(3*t+seed)+.13*math.sin(5*t+seed*2)
                    lo, la = math.radians(lon-130+w*fr*j*math.cos(t)), math.radians(max(-85, min(85, lat+h*fr*j*math.sin(t))))
                    r = R*(1.014 if q < 6 else 1.0)
                    pts.append((r*math.cos(la)*math.cos(lo), r*math.cos(la)*math.sin(lo), r*math.sin(la)))
            F = [[q*n+i, q*n+n+i, q*n+n+(i+1) % n, q*n+(i+1) % n] for q in range(6) for i in range(n)]
            T = [t for a, b, c, d in F for t in ([a, b, c], [a, c, d])]
            T = [t for t in T if len({tuple(np.round(pts[v], 6)) for v in t}) == 3]
            emit(np.array(pts), T, 'gloss'+('#5a9a4a', '#6aa850', '#c8a850', '#7aa85a')[k % 4])
        [ball(R*1.006, m='white', seg=24, rows=5, lo=a, hi=b) for a, b in ((74, 90), (-90, -74))]


@asset('home', 'school-backpack-books', SC, 'bag student')
def _():
    b = 'cloth#3a6ab0'
    loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .8, 4)] for z, w, d in ((0, .15, .08), (.03, .17, .1), (.3, .17, .1), (.4, .15, .085), (.44, .1, .05))], b, sm=2); box(.27, .06, .2, (0, -.105, .04), 'cloth#2f5490', b=.025); tube([(-.13, -.135, .2), (.13, -.135, .2)], .004, 'steel', 6, 0); tube([(-.168, 0, .22), (-.13, -.02, .4), (0, -.02, .447), (.13, -.02, .4), (.168, 0, .22)], .005, 'steel', 6, 3); tube([(-.03, .03, .43), (-.025, .03, .48), (.025, .03, .48), (.03, .03, .43)], .008, b, 8, 3)
    [tube([(s*.06, .09, .4), (s*.09, .15, .3), (s*.09, .15, .15), (s*.08, .09, .05)], .018, 'cloth#2f5490', 8, 4, flat=.4) for s in sides()]; ball(.02, (.1, -.14, .2), 'gloss#f0c030')
    for i, (c, a) in enumerate((('#c84a3a', 5), ('#e8b030', -8), ('#4a9a5a', 12))):
        with at(.34, -.02, i*.036, (0, 0, a)):
            box(.17, .24, .035, m='paper'+c, b=.003); box(.165, .235, .027, (.005, 0, .004), 'white', b=0)
    ball(.035, (.34, 0, .142), 'gloss#c8202a', s=(1, 1, .92)); rod((.34, 0, .17), (.345, 0, .19), .002, 'bark')


@asset('home', 'microscope-lab', LB, 'science optical')
def _():
    w, d = 'white', 'black'
    extr(rrect(.16, .2, .03, 4), .03, m=w, plane='xy', b=.008); extr(spline([(.06, .03), (.09, .03), (.095, .2), (.05, .33), (.0, .36), (-.01, .325), (.04, .28), (.06, .18)], 4, True), .045, m=w, plane='yz', b=.008); box(.12, .12, .012, (0, -.01, .14), d); box(.03, .05, .03, (0, .055, .12), d); cyl(.02, .03, (0, -.01, .1), d); cyl(.025, .02, (0, -.01, .03), 'glow#f8f4d8*1.4')
    [cyl(.022, .02, (s*.036, .08, .15), d, axis='x', seg=24) for s in sides()]; [cyl(.013, .03, (s*.04, .08, .15), 'steel', axis='x') for s in sides()]
    lathe([(0, 0), (.026, .005), (.03, .02), (.02, .03), (0, .03)], (0, -.01, .285), 'steel', 22)
    [rod((.0+.014*math.cos(a), -.01+.014*math.sin(a), .29), (.03*math.cos(a), -.01+.03*math.sin(a), .225 if k else .19), .009, 'chrome', .006) for k, a in enumerate((-1.57, .5, 2.6))]
    rod((0, -.01, .31), (0, -.1, .46), .017, d); rod((0, -.1, .46), (0, -.118, .49), .021, 'steel'); box(.075, .022, .0015, (0, -.02, .152), 'glass', b=0); ball(.006, (0, -.02, .1535), 'gem#d03a6a', s=(1, 1, .2), seg=10, rows=6)


@asset('home', 'chemistry-set-bubbling', LB+' puzzle-platformer', 'science flask beaker burner')
def _():
    box(.62, .28, .02, m='wood#6a4a34'); rod((-.2, .09, .02), (-.2, .09, .46), .006, 'steel'); rod((-.2, .09, .3), (-.2, .0, .3), .005, 'steel'); torus(.03, .004, (-.2, -.03, .3), 'steel', seg=20, seg2=5)
    lathe([(0, 0), (.04, .008), (.055, .045), (.045, .08), (.014, .11), (.013, .16), (.017, .162)], (-.2, -.03, .19), 'glass', 28); lathe([(0, .004), (.036, .01), (.0525, .045), (.05, .058), (0, .058)], (-.2, -.03, .19), 'liquid#4ae06a', 26); lathe([(0, 0), (.035, 0), (.03, .012), (.01, .018), (.01, .09), (0, .09)], (-.2, -.03, .02), 'steel', 20); flame(.07, .012, (-.2, -.03, .11))
    [ball(.005+.002*(i % 3), (-.2+.025*math.cos(i*2.4), -.03+.025*math.sin(i*2.4), .25), 'glass', seg=7, rows=5) for i in range(6)]
    tube([(-.2, -.03, .35), (-.2, -.03, .4), (-.12, -.03, .42), (-.03, -.03, .36), (0, -.03, .22), (0, -.03, .16)], .005, 'glass', 8)
    lathe([(0, 0), (.055, 0), (.055, .01), (.015, .1), (.015, .13), (.019, .132)], (0, -.03, .02), 'glass', 28); lathe([(0, .003), (.052, .003), (.052, .01), (.038, .045), (0, .045)], (0, -.03, .02), 'liquid#b05ae0', 26)
    lathe([(0, 0), (.036, 0), (.036, .095), (.039, .098)], (.12, -.04, .02), 'glass', 26); lathe([(0, .003), (.0345, .003), (.0345, .06), (0, .06)], (.12, -.04, .02), 'liquid#f0903a', 24)
    box(.16, .05, .012, (.2, .08, .09), 'pine'); box(.16, .05, .012, (.2, .08, .025), 'pine'); [box(.012, .05, .08, (.2+s*.075, .08, .02), 'pine') for s in sides()]
    for i, c in enumerate(('#e04a4a', '#4a9ae0', '#f0d03a', '#4ae06a')):
        lathe([(0, .0), (.007, .003), (.01, .012), (.01, .11), (.012, .112)], (.15+i*.034, .08, .037), 'glass', 14); lathe([(0, .001), (.0065, .004), (.009, .012), (.009, .05+.012*i), (0, .05+.012*i)], (.15+i*.034, .08, .037), 'liquid'+c, 12)


@asset('home', 'skeleton-anatomy-model', LB+' '+SC, 'science bones classroom')
def _():
    B = 'bone'
    for i in ring(4, 0, 45):
        rod((0, 0, .04), (.26, 0, .04), .014, 'black'); ball(.025, (.26, 0, .025), 'rubber', seg=10, rows=7)
    rod((0, .06, .04), (0, .06, .9), .012, 'steel')
    P = [(0, .03, .92), (0, .02, 1.05), (0, .04, 1.2), (0, .05, 1.34), (0, .02, 1.46), (0, 0, 1.52)]
    q = spline(P, 4)
    [ball(.024-.0004*i, tuple(p), B, s=(1, .8, .62), seg=7, rows=5) for i, p in enumerate(q)]
    for i in range(9):
        z = 1.4-i*.036
        R = .085+.05*math.sin(min(1, i/6)*math.pi*.5)
        for s in sides():
            tube([(0, .045, z), (s*R*.9, .05, z-.01), (s*R, -.02, z-.035), (s*(.03+.03*max(0, i-5)*.5), -.095, z-.05)], .007, B, 5, 4)
    box(.03, .012, .17, (0, -.1, 1.17), B, b=.005)
    sdf([((s*.02, .02, .95), (s*.1, .01, .99), .03, .035, '#ffffff') for s in sides()]+[((s*.1, .01, .97), (s*.05, -.03, .87), .025, .02, '#ffffff') for s in sides()], .02, 36, 'bone#ffffff')
    for s in sides():
        rod((s*.02, -.07, 1.42), (s*.17, 0, 1.44), .009, B); extr(spline([(0, 0), (.07, .1), (-.02, .11)], 4, True), .01, (s*.1, .075, 1.3), B)
        for a, b, r in (((s*.18, 0, 1.42), (s*.21, 0, 1.13), .013), ((s*.2, .01, 1.11), (s*.215, -.03, .87), .008), ((s*.225, 0, 1.11), (s*.235, -.03, .87), .008), ((s*.1, 0, .9), (s*.085, 0, .5), .017), ((s*.08, 0, .47), (s*.08, .01, .1), .014), ((s*.105, .01, .45), (s*.1, .015, .1), .007)):
            rod(a, b, r, B, r*.9); [ball(r*1.65, p, B, seg=8, rows=5) for p in (a, b)]
        [rod((s*(.225+.0*i)+(i-1.5)*.012, -.035, .84), (s*.235+(i-1.5)*.02, -.05, .72), .005, B, .003, 6) for i in range(4)]; ball(.02, (s*.083, -.02, .49), B, seg=10, rows=7)
        sdf([((s*.085, .04, .07), (s*.095, -.12, .055), .025, .018, '#ffffff')], .01, 18, 'bone#ffffff')
    sdf([((0, .01, 1.64), None, (.07, .085, .075), 0, '#ffffff'), ((0, -.035, 1.575), None, (.045, .045, .04), 0, '#ffffff')], .02, 46, B, cuts=[((s*.029, -.07, 1.63), None, (.018, .035, .017), 0, '#ffffff') for s in sides()]+[((0, -.08, 1.6), None, (.009, .02, .012), 0, '#ffffff')]); tube([(-.045, -.0, 1.56), (-.035, -.06, 1.525), (0, -.078, 1.52), (.035, -.06, 1.525), (.045, 0, 1.56)], .011, B, 7); [box(.0065, .009, .013, (x, -.077+abs(x)*.5, 1.533), 'white', b=.001) for x in np.linspace(-.024, .024, 7)]


@asset('scifi', 'specimen-tank-alien', LB+' metroidvania', 'laboratory tube creature')
def _():
    cyl(.55, .35, m='gunmetal', b=.04, seg=36); torus(.5, .04, (0, 0, .36), 'steel', seg=40, seg2=8); cyl(.47, 1.7, (0, 0, .36), 'glass', seg=40); cyl(.55, .3, (0, 0, 2.05), 'gunmetal', b=.04, seg=36); torus(.5, .04, (0, 0, 2.05), 'steel', seg=40, seg2=8); cyl(.42, .02, (0, 0, .365), 'glow#5affb0*1.4', seg=36); cyl(.42, .02, (0, 0, 2.03), 'glow#5affb0*1.1', seg=36)
    c = '#8ab898'
    sdf([((0, 0, 1.45), None, (.15, .17, .17), 0, c), ((0, -.05, 1.32), None, (.08, .09, .08), 0, c), ((0, 0, 1.25), (0, .03, .95), .07, .1, c)]+[p for s in sides() for p in (((s*.08, 0, 1.15), (s*.17, -.06, .98), .035, .025, c), ((s*.17, -.06, .98), (s*.08, -.14, .92), .025, .02, c), ((s*.06, .02, .92), (s*.1, -.12, .8), .05, .035, c), ((s*.1, -.12, .8), (s*.06, .0, .66), .032, .02, c))], .035, 60, 'skin#ffffff')
    [ball(.05, (s*.068, -.135, 1.41), 'gloss#101418', s=(.75, .4, 1), rot=(0, s*-25, 0), seg=16, rows=10) for s in sides()]; tube([(0, .1, 1.3), (.1, .2, 1.5), (.12, .2, 1.8), (.05, .1, 2.05)], .015, 'rubber', 7)
    [ball(rand(.01, .022), (.32*math.cos(i*2.4), .32*math.sin(i*2.4), .5+i*.09), 'glass', seg=8, rows=6) for i in range(15)]
    box(.34, .1, .22, (0, -.54, .08), 'black', b=.01); box(.28, .02, .14, (0, -.595, .12), 'glow#5affb0*.9'); [tube([(s*.45, .3, .2), (s*.7, .35, .05), (s*.9, .3, .03)], .035, 'rubber', 8) for s in sides()]


@asset('home', 'telescope-tripod-star', SC+' space-exploration', 'astronomy science')
def _():
    for i in ring(3, 0, 90):
        beam((.05, 0, .92), (.42, 0, 0), .03, .045, 'oak', (0, 1, 0)); rod((.0, 0, .45), (.22, 0, .47), .006, 'steel')
    cyl(.06, .08, (0, 0, .9), 'brass'); box(.05, .06, .12, (0, 0, .96), 'brass')
    with node('tube', 0, 0, 1.14, (-32, 0, 0)):
        cyl(.055, .9, (0, -.1, 0), 'white', axis='y', seg=30); cyl(.066, .14, (0, -.55, 0), 'brass', axis='y', seg=30); cyl(.058, .015, (0, -.622, 0), 'gloss#1a2a4a', axis='y', seg=28); cyl(.03, .16, (0, .42, 0), 'brass', axis='y'); cyl(.02, .06, (0, .5, 0), 'black', axis='y'); [torus(.057, .006, (0, y, 0), 'brass', axis='y', seg=28, seg2=6) for y in (-.2, .1, .34)]; cyl(.014, .22, (.0, .15, .085), 'black', axis='y'); [box(.01, .02, .03, (0, y, .05), 'brass') for y in (.08, .22)]; cyl(.022, .08, (0, .36, -.0), 'brass', axis='x')


@asset('home', 'atom-model-display', LB+' '+SC, 'science physics desk')
def _():
    lathe([(0, 0), (.08, 0), (.075, .015), (.02, .025), (.008, .05), (.008, .1), (0, .1)], m='black', seg=28)
    with node('atom', 0, 0, .23):
        for i in range(12):
            z = 1-2*(i+.5)/12
            a = i*2.4
            ball(.019, (.026*math.sqrt(1-z*z)*math.cos(a), .026*math.sqrt(1-z*z)*math.sin(a), .026*z), 'gloss#d8302a' if i % 2 else 'gloss#e8e4dc', seg=14, rows=9)
        for i, c in enumerate(('#3f8fd0', '#4ab05a', '#f0b030')):
            with at(rot=(68, 0, i*60)):
                torus(.125, .0025, m='chrome', seg=48, seg2=6); [ball(.011, (s*.125*math.cos(.8+i), s*.125*math.sin(.8+i), 0), 'gloss'+c, seg=14, rows=9) for s in sides()]
    rod((0, 0, .1), (0, 0, .2), .004, 'chrome')


# ---- parties
PY = 'party-minigames life-sim one-tap-casual'


@asset('play', 'balloon-bunch-party', PY, 'birthday celebration')
def _():
    C = ('#e8304a', '#3f8fe0', '#f0c020', '#4ac060', '#f070b0', '#8a5ae0', '#f08a2a')
    for i, c in enumerate(C):
        a, r = i*TAU/6, (.0 if i == 6 else .26)
        x, y, z = r*math.cos(a), r*math.sin(a), 1.65+(.22 if i == 6 else .09*(i % 2))
        with at(x, y, z, (-r*60*math.sin(a), r*60*math.cos(a), 0)):
            lathe([(0, -.2), (.016, -.2), (.01, -.185), (.07, -.13), (.14, 0), (.13, .09), (.075, .15), (0, .17)], m='gloss'+c, seg=26, sm=2); lathe([(.008, 0), (.02, -.02), (0, -.022)], (0, 0, -.19), 'gloss'+c, 10)
        tube([(x*.92, y*.92, z-.205), (x*.5, y*.5, 1.0), (0, 0, .25)], .002, 'white', 4, 4)
    box(.12, .12, .1, (0, 0, .0), 'gloss#f0c020', b=.01); box(.03, .124, .102, (0, 0, 0), 'gloss#e8304a', b=0); tube([(0, 0, .1), (0, 0, .25)], .004, 'white', 5, 0); [torus(.03, .008, (s*.03, 0, .13), 'gloss#e8304a', rot=(80, 0, s*25), seg=16, seg2=6) for s in sides()]


@asset('play', 'pinata-donkey', PY, 'fiesta candy party')
def _():
    C = ('#e8304a', '#f0c020', '#3f9ae0', '#4ac060', '#f070b0', '#f08a2a')
    rope([(0, .0, 1.6), (0, 0, 1.12)], .008)
    def fringe(p, q, r0, r1, n, k0=0):
        p, q = np.array(p), np.array(q)
        d = (q-p)/np.linalg.norm(q-p)
        u = np.cross(d, (1, 0, 0)) if abs(d[0]) < .9 else np.cross(d, (0, 1, 0)); u /= np.linalg.norm(u); w = np.cross(d, u)
        for i in range(n):
            t0, t1 = i/n, (i+1.35)/n
            c = lambda t, r: [tuple(p+(q-p)*t+(u*math.cos(a)+w*math.sin(a))*r) for a in np.arange(16)*TAU/16]
            R = r0+(r1-r0)*(i+.5)/n
            loft([c(t0, R*.9), c(min(t1, 1.06), R*1.1)], 'cloth'+C[(i+k0) % 6], soft=30)
    fringe((0, .3, .78), (0, -.3, .82), .16, .16, 8); fringe((0, -.26, .86), (0, -.42, 1.12), .1, .085, 4, 2); fringe((0, -.38, 1.14), (0, -.66, 1.02), .1, .06, 5, 4)
    for x in sides():
        [fringe((x*.09, y, .7), (x*.1, y, .34), .06, .05, 6, 1) for y in (-.2, .22)]; tube([(x*.05, -.38, 1.2), (x*.08, -.36, 1.34), (x*.09, -.38, 1.42)], [.03, .034, .006], 'cloth#f070b0', 8, flat=.5); ball(.022, (x*.082, -.5, 1.13), 'white', seg=12, rows=8); ball(.012, (x*.1, -.508, 1.13), 'black', seg=9, rows=6)
    tube([(0, .32, .82), (0, .45, .78), (0, .5, .6)], [.03, .025, .05], 'cloth#e8304a', 9); [box(.02, .035, .09, (0, -.3-.035*i, 1.02+.055*i), 'cloth'+C[i % 6]) for i in range(5)]
    for i in range(12):
        a = i*2.4
        ball(.018, (.28*math.sqrt(i/12)*math.cos(a), .28*math.sqrt(i/12)*math.sin(a), .018), 'gloss'+C[i % 6], s=(1.4, 1, 1), rot=(0, 0, i*50), seg=9, rows=6)


@asset('play', 'gift-boxes-stacked', PY+' idle-and-incremental', 'present birthday christmas')
def _():
    for x, y, z, w, h, a, c, r in ((-.02, 0, 0, .42, .3, 8, '#d8303a', '#f0d060'), (.0, .01, .32, .32, .22, -14, '#3f8fd0', '#f4f4f0'), (.0, 0, .56, .2, .16, 20, '#4ab060', '#e8304a'), (.4, -.12, 0, .24, .24, 35, '#8a5ad8', '#f0a0d0')):
        with at(x, y, z, (0, 0, a)):
            box(w, w, h*.82, m='gloss'+c, b=.004); box(w*1.06, w*1.06, h*.2, (0, 0, h*.8), 'gloss'+c, b=.005)
            [box(w*1.075 if k else w*.14, w*.14 if k else w*1.075, h*1.012+.002*k, m='cloth'+r, b=.002) for k in range(2)]
            for i in range(4):
                b = i*math.pi/2+.78
                torus(w*.13, w*.04, (w*.12*math.cos(b), w*.12*math.sin(b), h*1.03+w*.06), 'cloth'+r, rot=(62, 0, math.degrees(b)+0), seg=18, seg2=6)
            ball(w*.05, (0, 0, h*1.03+w*.05), 'cloth'+r, seg=10, rows=7)


@asset('play', 'party-table-snacks', PY+' cooking-and-time-management', 'birthday food drink')
def _():
    legs(1.6, .7, .72, .05, 'white'); box(1.7, .8, .03, (0, 0, .72), 'white'); sheet(lambda u, v: (.88*np.sign(math.cos(u*TAU))*abs(math.cos(u*TAU))**.25*(1+.02*v), .43*np.sign(math.sin(u*TAU))*abs(math.sin(u*TAU))**.25*(1+.03*v), .757-.26*v-.02*math.cos(u*TAU*12)*v), 96, 4, 'cloth#f0a8c0', .006); extr(rrect(1.75, .85, .05, 3), .008, (0, 0, .752), 'cloth#f0a8c0', 'xy')
    z = .76
    cyl(.15, .1, (0, .05, z+.02), 'food#f8e8d8', b=.012, seg=30); cyl(.17, .02, (0, .05, z), 'silver', seg=30); torus(.145, .014, (0, .05, z+.12), 'food#e86a8a', seg=30, seg2=7)
    for i in range(6):
        a = i*TAU/6
        x, y = .1*math.cos(a), .05+.1*math.sin(a); cyl(.005, .06, (x, y, z+.12), 'gloss'+('#3f9ae0', '#f0c020')[i % 2], seg=8); ball(.008, (x, y, z+.19), 'glow#ffc040*2', s=(.7, .7, 1.5), seg=8, rows=6)
    for x, c in ((-.5, '#e8c060'), (.52, '#e8a040')):
        lathe([(0, 0), (.06, 0), (.12, .06), (.115, .06), (.055, .008), (0, .008)], (x, .12, z), 'gloss#3f8fd0', 24); [box(.05, .04, .006, (x+.06*math.cos(i*2.4)*math.sqrt(i/20), .12+.06*math.sin(i*2.4)*math.sqrt(i/20), z+.045+.02*(1-i/20)), 'food'+c, (rand(-50, 50), rand(-50, 50), 0), b=.001) for i in range(20)]
    for i in range(6):
        x, y, c = -.68+i*.27, -.22, ('#e8304a', '#f0c020', '#4ac060')[i % 3]
        lathe([(0, 0), (.025, 0), (.034, .08), (.031, .08), (.023, .005), (0, .005)], (x, y, z), 'gloss'+c, 18); cyl(.029, .003, (x, y, z+.065), 'liquid#f0902a', seg=16); rod((x, y, z+.02), (x+.025, y, z+.14), .003, 'white', seg=6)


@asset('play', 'disco-ball-stand', PY+' tap-rhythm rhythm-action', 'dance party mirror light')
def _():
    lathe([(0, 0), (.3, 0), (.28, .04), (.04, .07), (0, .07)], m='black', seg=30); tube([(0, .0, .05), (0, 0, 1.9), (0, -.0, 2.05), (0, -.25, 2.1), (0, -.4, 2.1)], .02, 'black', 9, 3); rod((0, -.4, 2.1), (0, -.4, 1.85), .005, 'steel'); cyl(.05, .04, (0, -.4, 1.83), 'steel')
    with node('ball', 0, -.4, 1.6):
        R = .23
        ball(R*.97, m='gunmetal', seg=24, rows=16)
        for j in range(13):
            e = math.radians(-84+j*14)
            n = max(4, int(TAU*R*math.cos(e)/.056))
            for i in range(n):
                a = i*TAU/n+j*.2
                with at(R*math.cos(e)*math.cos(a), R*math.cos(e)*math.sin(a), R*math.sin(e), (0, -math.degrees(e), math.degrees(a))):
                    box(.008, .05, .05, m='chrome', c=True, b=0)
    for k, (x, c) in enumerate(((-.5, '#ff3a8a'), (.5, '#3a9aff'))):
        with at(x, 0, .0):
            box(.2, .16, .04, m='black')
            with at(0, 0, .16, (35, 0, -x*50)):
                cyl(.08, .16, m='black', axis='y', seg=22); cyl(.07, .01, (0, -.082, 0), 'glow'+c+'*2', axis='y', seg=20)


@asset('play', 'fireworks-rocket-set', PY, 'new year celebration')
def _():
    box(.6, .16, .05, m='pine'); [box(.04, .14, .3, (s*.28, 0, .05), 'pine') for s in sides()]; box(.6, .03, .04, (0, .06, .3), 'pine')
    for i, (c, d, h) in enumerate((('#d8303a', '#f0d040', .5), ('#3f6ad0', '#f4f4f0', .62), ('#4ab060', '#f070b0', .5), ('#f08a2a', '#8a5ad8', .58))):
        with at(-.195+i*.13, 0, .06, (-6, 0, 0)):
            rod((0, .035, 0), (0, .035, h), .006, 'pine'); cyl(.032, .22, (0, 0, h-.18), 'paper'+c, seg=22); [cyl(.0328, .02, (0, 0, h-.16+k*.06), 'paper'+d, seg=22) for k in range(3)]; lathe([(.045, 0), (0, .09)], (0, 0, h+.04), 'paper'+d, 22); cyl(.022, .02, (0, 0, h-.2), 'black'); tube([(0, 0, h-.2), (.01, -.02, h-.25), (0, -.03, h-.28)], .002, 'rope', 5)
    [cyl(.015, .13, (.4+.035*(i % 3), -.02+.03*(i // 3), .015), 'paper#c8202a', axis='y', seg=12) for i in range(3)]


@asset('play', 'karaoke-machine-party', PY+' tap-rhythm', 'singing microphone screen')
def _():
    box(.5, .4, .95, m='black', b=.03); [cyl(.15, .02, (0, -.2, .25+i*.36), 'gunmetal', axis='y', seg=30) for i in range(2)]; [lathe([(0, .02), (.03, .015), (.05, .03), (.12, .0), (.13, -.01)], (0, -.205, .25+i*.36), 'rubber', 28, (90, 0, 0)) for i in range(2)]; [torus(.15, .012, (0, -.212, .25+i*.36), f"glow{('#ff3a9a', '#3ad0ff')[i]}*1.5", axis='y', seg=32, seg2=6) for i in range(2)]
    box(.5, .3, .08, (0, .02, .95), 'gunmetal', (12, 0, 0), b=.02); [cyl(.02, .02, (-.17+i*.085, -.04, 1.03), 'chrome', rot=(12, 0, 0)) for i in range(5)]
    with at(0, .12, 1.08, (-8, 0, 0)):
        box(.56, .04, .36, m='black', b=.012); box(.52, .006, .32, (0, -.02, .02), 'glow#3a2a8a*1.0', b=0); text('SING!', .08, (0, -.024, .2), 'glow#ffffff*1.4', t=.004); [box(.3-.08*i, .005, .02, (0, -.024, .13-.045*i), 'glow#ff9ad0*1.3', b=0) for i in range(2)]
    for s in sides():
        tube([(s*.25, -.1, .9), (s*.32, -.12, .92), (s*.34, -.12, 1.0)], .01, 'chrome'); rod((s*.34, -.12, .85), (s*.34, -.12, 1.03), .013, 'black', .017); ball(.03, (s*.34, -.12, 1.05), 'chrome', seg=16, rows=10)


@asset('play', 'photo-booth-curtain', PY+' life-sim', 'pictures arcade fun')
def _():
    r = 'gloss#d8344a'
    box(1.7, .9, .1, m='gunmetal'); box(.75, .86, 1.85, (-.45, 0, .1), r, b=.03); box(.05, .86, 1.85, (.82, 0, .1), r); box(1.7, .05, 1.85, (0, .42, .1), r); box(1.72, .92, .14, (0, 0, 1.95), r, b=.03); box(1.6, .1, .32, (0, -.38, 2.09), 'white', b=.02); text('PHOTO', .2, (0, -.44, 2.14), 'gloss#d8344a', t=.015)
    sheet(lambda u, v: (-.05+.55*u, -.4+.03*math.sin(u*TAU*5), 1.9-1.45*v), 50, 1, 'cloth#2a2a5a', .012); rod((-.07, -.4, 1.9), (.82, -.4, 1.9), .012, 'chrome'); cyl(.17, .05, (.45, .0, .5), 'black', seg=24); cyl(.03, .4, (.45, 0, .1), 'chrome')
    box(.5, .02, .7, (-.45, -.435, 1.0), 'white', b=.004)
    for i in range(4):
        with at(-.45, -.448, 1.04+i*.16):
            box(.18, .004, .14, m='paper'+('#a8d0f0', '#f0d0a0', '#c8f0b0', '#f0b0c8')[i], b=0); ball(.035, (0, -.002, .07), 'skin#e0a880', s=(.9, .1, 1), seg=12, rows=8); ball(.05, (0, -.001, .01), 'cloth#4a5a8a', s=(1.1, .08, .7), seg=12, rows=8)
    box(.2, .03, .06, (-.45, -.44, .7), 'black'); box(.06, .01, .13, (-.45, -.46, .6), 'white', (-12, 0, 0), b=0); [ball(.025, (-.72+i*.18, -.44, 2.38+.0*i), 'glow#fff0b0*1.5', seg=10, rows=7) for i in range(9)]


@asset('play', 'bouncy-castle-inflatable', PY+' physics-sandbox', 'kids jump fair')
def _():
    r, y, b = 'gloss#e8384a', 'gloss#f0c828', 'gloss#3f8fe0'
    [cyl(.2, 3.6, (-1.8+i*.4, 0, .2), b if i % 2 else y, axis='y', seg=18, b=.08) for i in range(10)]; box(3.98, 3.56, .2, m=b, b=.08)
    for x in sides():
        [cyl(.2, 3.3, (x*1.9, 0, .55+i*.36), r if i % 2 else y, axis='y', seg=16, b=.08) for i in range(4)]
    [cyl(.2, 3.8, (0, 1.75, .55+i*.36), r if i % 2 else y, axis='x', seg=16, b=.08) for i in range(4)]
    for x in sides():
        for q in sides():
            cyl(.36, 2.5, (x*1.9, q*1.7, 0), r, b=.12, seg=24); torus(.33, .1, (x*1.9, q*1.7, 2.45), y, seg=24, seg2=9); lathe([(.4, 0), (.42, .05), (.12, .75), (0, .85)], (x*1.9, q*1.7, 2.5), b, 24)
            rod((x*1.9, q*1.7, 3.3), (x*1.9, q*1.7, 3.6), .012, 'steel'); extr([(0, 0), (.3, .1), (0, .2)], .015, (x*1.9, q*1.7, 3.38), r)
    box(1.6, .8, .25, (0, -2.15, 0), y, b=.11); tube([(-1.55, -1.7, 1.9), (-.8, -1.7, 2.3), (0, -1.7, 2.42), (.8, -1.7, 2.3), (1.55, -1.7, 1.9)], .19, y, 14, 4); box(.4, .5, .4, (2.6, 1.2, 0), 'plastic#5a6068'); tube([(2.4, 1.2, .2), (2.2, 1.2, .2), (1.95, 1.2, .15)], .12, 'cloth#8a9098', 10)


@asset('play', 'mask-carnival-venetian', PY+' visual-novel', 'masquerade costume')
def _():
    with at(0, 0, .28):
        def f(u, v):
            a = (u-.5)*2.5
            x = .115*math.sin(a)*1.05
            z = (v-.5)*(.1+.035*math.sin(abs(a)*1.6))+.025*abs(math.sin(a))
            return x, -.09*math.cos(a)-.02*math.exp(-(a/.18)**2)*(1-v)+.0, z
        nu, nv = 36, 14
        V, keep = [], []
        for j in range(nv+1):
            for i in range(nu+1):
                V.append(f(i/nu, j/nv))
        V = np.array(V)
        for i in range(nu):
            for j in range(nv):
                q = [j*(nu+1)+i, j*(nu+1)+i+1, (j+1)*(nu+1)+i+1, (j+1)*(nu+1)+i]
                c = V[q].mean(0)
                if min(math.hypot((c[0]-s*.047)/.026, (c[2]-.005)/.014) for s in sides()) < 1:
                    continue
                keep += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
        emit(V, keep, 'gloss#7a1f6a'); emit(V+[0, .004, 0], [k[::-1] for k in keep], 'gold')
        for s in sides():
            tube([(s*.047+.029*math.cos(t), -.0905*math.cos((s*.047+.029*math.cos(t))/.115)-.004, .005+.017*math.sin(t)) for t in np.linspace(0, TAU, 20, endpoint=False)], .0035, 'gold', 6, 0, True)
        tube([f(u, 1) for u in np.linspace(0, 1, 26)], .004, 'gold', 6, 0); tube([f(u, 0) for u in np.linspace(0, 1, 26)], .004, 'gold', 6, 0); ball(.014, (0, -.098, .055), 'gem#2ac0a0', s=(.9, .5, 1.2))
        for i in range(7):
            a = -.6+i*.2
            plume([(.02*math.sin(a), -.085, .05), (.1*math.sin(a), -.07, .14), (.2*math.sin(a), -.04, .2+.06*math.cos(a*2))], .045, 14, 'leaf', ('#2ac0a0', '#7a3ad0') if i % 2 else ('#f0c040', '#e84a8a'), .009, r=(.0025, .001))
    rod((.12, -.02, .28), (.15, -.02, 0), .005, 'gold')


# ---- winter holidays
XM = 'life-sim merge-puzzle match-3 endless-runner'


@asset('nature', 'christmas-tree-decorated', XM, 'holiday festive ornaments')
def _():
    rod((0, 0, 0), (0, 0, 2.1), .06, 'bark', .015); lathe([(0, 0), (.16, 0), (.2, .24), (0, .24)], m='gloss#c8202a', seg=26); torus(.2, .015, (0, 0, .23), 'gold', seg=28, seg2=6)
    R = lambda z: .82*(1-(z-.35)/1.85)+.02
    for j in range(16):
        z = .4+j*.106
        r = R(z)
        n = max(6, int(24*r+6))
        for i in range(n):
            a = i*TAU/n+j*.37
            leaf(r*1.0, .17, (0, 0, z+.13), 'leaf', (0, 12, math.degrees(a)), droop=.25, n=3, t=0, tint=('#1f5a34', '#3f8a4a'))
    C = ('#d8202a', '#f0c030', '#3f7fd8', '#e8e8f0')
    for i in range(44):
        t = (i+.5)/44
        z = .42+1.55*t
        a = i*2.4
        r = R(z)*.93
        ball(.034 if i % 3 else .026, (r*math.cos(a), r*math.sin(a), z-.02), ('gloss' if i % 2 else 'glow')+C[i % 4]+('' if i % 2 else '*1.2'), seg=12, rows=8)
    tube([(R(z)*.97*math.cos(q), R(z)*.97*math.sin(q), z) for q, z in ((k*.3, .42+k*.0142) for k in range(105))], .011, 'gold', 5, 0)
    with at(0, 0, 2.2):
        loft([[(x*k, y, z*k) for x, z in star(5, .13, .055)] for y, k in ((-.035, .05), (0, 1), (.035, .05))], 'glow#ffe060*1.4', soft=5)


@asset('creatures', 'reindeer-red-nose', XM, 'christmas holiday deer')
def _():
    quadruped(1.0, .95, .19, neck=(.2, .34), head=(.1, .26), leg=.045, coat='#8a5a3a', belly='#d8b890', sock='#5a3a26', tail=('thin', .12), ears=('point', .1), nose='#e81a1a', hoof='#2a1c14')
    P = None
    for s in sides():
        q = spline([(s*.045, -.56, 1.27), (s*.16, -.48, 1.46), (s*.26, -.52, 1.64), (s*.24, -.62, 1.8)], 4)
        tube(q, list(np.linspace(.018, .007, len(q))), 'bone#a8865a', 8, 0)
        for k, d in ((3, (.02, -.12, .1)), (6, (.12, 0, .1)), (9, (.1, .05, .1))):
            p = np.array(q[min(k, len(q)-1)])
            tube([tuple(p), tuple(p+np.array([s*d[0]*.6, d[1]*.6, d[2]*.4])), tuple(p+np.array([s*d[0], d[1], d[2]]))], [.012, .01, .004], 'bone#a8865a', 7)
    ball(.036, (0, -.885, 1.135), 'gloss#e81a1a', seg=14, rows=10)
    torus(.13, .022, (0, -.5, 1.05), 'cloth#c8202a', rot=(48, 0, 0), seg=26, seg2=8); ball(.03, (0, -.62, .95), 'gold')


@asset('vehicles', 'santa-sleigh-gifts', XM, 'christmas holiday')
def _():
    r = 'gloss#b81f2a'
    for s in sides():
        tube([(s*.5, 1.1, .1), (s*.5, -.6, .06), (s*.5, -1.3, .1), (s*.5, -1.7, .4), (s*.5, -1.55, .72), (s*.5, -1.35, .6)], .035, 'gold', 9, 5); [rod((s*.5, y, .08), (s*.45, y, .42), .025, 'gold') for y in (-.7, .1, .8)]
        o = spline([(-1.0, .42), (.9, .42), (1.2, .8), (1.3, 1.5), (1.05, 1.5), (.75, 1.05), (.1, .85), (-.6, .9), (-1.1, 1.15), (-1.4, 1.0), (-1.25, .6)], 4, True)
        extr(o, .06, (s*.52, 0, 0), r, 'yz', b=.02); tube([(s*.56, y, z) for y, z in o], .016, 'gold', 6, 0, True); extr(star(5, .12, .05), .02, (s*.56, .5, .72), 'gold', 'yz')
    box(1.02, 2.1, .06, (0, -.05, .42), r); box(1.0, .08, .55, (0, -1.15, .45), r, (18, 0, 0)); box(1.0, .1, .95, (0, 1.05, .5), r, (-10, 0, 0)); box(.98, .45, .12, (0, -.25, .72), 'cloth#f0e8dc', b=.04); box(.98, .1, .42, (0, .02, .75), 'cloth#f0e8dc', b=.04); box(.98, .3, .26, (0, -.2, .46), 'walnut')
    blob(.42, (0, .55, .95), 'cloth#7a4a2a', (1.0, .85, 1.05), n=.1, sub=3)
    for i, (x, y, z, c, d) in enumerate(((-.22, .45, 1.28, '#3f8fd0', '#f0f0ec'), (.2, .5, 1.3, '#4ab060', '#e8304a'), (0, .7, 1.36, '#f0c030', '#c8202a'))):
        with at(x, y, z, (10*i-10, 12-10*i, i*35)):
            box(.24, .24, .2, m='gloss'+c, b=.005); [box(.246 if k else .05, .05 if k else .246, .206+.001*k, (0, 0, -.002-.001*k), 'cloth'+d, b=0) for k in range(2)]


@asset('play', 'stocking-fireplace-mantel', XM, 'christmas holiday cosy')
def _():
    b = 'brick#9a5040'
    [box(.35, .5, 1.1, (s*.65, 0, 0), b) for s in sides()]; box(1.65, .5, .3, (0, 0, 1.05), b); box(.95, .05, 1.05, (0, .22, 0), 'stone#2a2624'); box(1.95, .62, .08, (0, -.03, 1.35), 'walnut', b=.015); box(1.8, .9, .06, (0, -.15, -.02), 'stone#5a5650'); box(1.5, .4, 1.0, (0, .05, 1.43), b)
    [rod((-.25+i*.05, .02-.05*i, .12+.05*(i % 2)), (.25-i*.03, -.02+.05*i, .12+.06*i), .045, 'bark') for i in range(3)]; [flame(h, .07, (x, .0, .16)) for x, h in ((-.13, .32), (.02, .45), (.15, .3))]; [rod((-.38, y, .1), (.38, y, .1), .012, 'blackiron') for y in (-.12, .1)]; [rod((s*.3, -.15, 0), (s*.3, -.15, .3), .015, 'blackiron') for s in sides()]
    for i, c in enumerate(('#c8202a', '#2a7a3a', '#c8202a')):
        with at(-.55+i*.55, -.36, 1.3):
            sdf([((0, 0, 0), (0, 0, -.2), .05, .05, '#ffffff'), ((0, 0, -.22), (.07, 0, -.27), .05, .042, '#ffffff')], .02, 32, 'cloth'+c); cyl(.062, .05, (0, 0, -.02), 'fur#f8f4ec', b=.015); [rod((x, 0, .0), (x*1.2, .0, .09), .008, 'gloss'+d) for x, d in ((-.02, '#f0c030'), (.02, '#f4f4f0'))]
    for i in range(46):
        t = i/45
        x = -.95+1.9*t
        z = 1.43-.1*abs(math.sin(t*math.pi*3))
        [leaf(.09, .03, (x, -.33, z), 'leaf#2f6a3a', (a*60, rand(-40, 40), rand(0, 360)), t=0) for a in range(4)]
        if i % 4 == 0:
            ball(.018, (x, -.37, z), 'glow'+('#ffd060', '#ff5a4a', '#5ac0ff')[i//4 % 3]+'*1.4', seg=8, rows=6)
    [(cyl(.025, h, (x, -.1, 1.43), 'wax#f0e4cc', seg=14), flame(.05, .01, (x, -.1, 1.43+h))) for x, h in ((-.85, .16), (.85, .2), (-.78, .1))]
    torus(.2, .05, (0, -.17, 1.95), 'leaf#2f6a3a', axis='y', seg=26, seg2=8); [ball(.02, (.2*math.cos(a), -.22, 1.95+.2*math.sin(a)), 'gloss#c8202a', seg=9, rows=6) for a in np.arange(9)*TAU/9]; [torus(.045, .014, (s*.05, -.22, 1.75), 'cloth#c8202a', rot=(90, 0, s*15), seg=16, seg2=6) for s in sides()]


@asset('play', 'snow-globe-village', XM+' god-game', 'christmas ornament winter')
def _():
    lathe([(0, 0), (.09, 0), (.095, .015), (.085, .03), (.08, .055), (.075, .06), (0, .06)], m='mahogany', seg=40); torus(.079, .004, (0, 0, .058), 'gold', seg=40, seg2=6); ball(.095, (0, 0, .135), 'glass', seg=36, rows=22, lo=-52); lathe([(0, .012), (.05, .006), (.072, 0), (0, 0)], (0, 0, .062), 'snow', 28)
    with at(-.012, .005, .072):
        box(.036, .03, .024, m='wood#a8683a', b=.001); gable(.036, .03, .018, (0, 0, .024), 'snow', 'wood#a8683a', .005, .004); box(.007, .002, .012, (0, -.016, 0), 'walnut', b=0); [box(.006, .002, .006, (s*.011, -.016, .009), 'glow#ffd070*1.6', b=0) for s in sides()]; box(.006, .006, .016, (.01, .004, .036), 'brick')
    for x, y, h in ((.032, .012, .045), (-.045, .01, .035), (.02, -.03, .028), (.005, .038, .05)):
        cyl(.002, .01, (x, y, .068), 'bark', seg=6); [lathe([(h*(.33-.08*k), 0), (0, h*.42)], (x, y, .074+h*.24*k), 'leaf#2f6a44' if k % 2 == 0 else 'snow', 10) for k in range(3)]
    [ball(.0014, (.075*math.sqrt(1-z*z*.8)*math.cos(a)*q, .075*math.sqrt(1-z*z*.8)*math.sin(a)*q, .14+.07*z), 'snow', seg=5, rows=4) for a, z, q in ((i*2.4, -1+1.9*i/45+.0, rand(.4, 1)) for i in range(45))]


@asset('characters', 'elf-toymaker', XM+' '+RPG, 'christmas holiday helper')
def _():
    c, r, l = person(1.15, top='#2a8a3a', low='#c8202a', shoe='#2a8a3a', hair='#c87a30', head=1.35, eye='gloss#2a6a3a', sk='#f0c0a0', belt='plastic#1c1a1a', arms=(((-.2, -.02, .63), (-.15, -.17, .58)), ((.2, -.02, .63), (.15, -.17, .58))))
    q = .105*1.15/1.75*1.35
    tube([tuple(c+[0, .01, q*.55]), tuple(c+[0, .03, q*1.7]), tuple(c+[.08, .05, q*2.3]), tuple(c+[.17, .05, q*1.9])], [q*1.14, q*.75, q*.35, q*.1], 'cloth#2a8a3a', 18, 5); ball(.024, tuple(c+[.18, .05, q*1.8]), 'gold'); torus(q*1.1, q*.2, tuple(c+[0, .01, q*.6]), 'fur#f8f4ec', rot=(-8, 0, 0), seg=26, seg2=8)
    [leaf(.11, .06, tuple(c+[s*q*.85, 0, q*.05]), 'skin#f0c0a0', (90, -25, 0 if s > 0 else 180), droop=.1, t=.006) for s in sides()]
    lathe([(.07, .03), (.15, -.015), (.15, -.03), (.06, .01)], (0, 0, .93), 'cloth#c8202a', 20, flute=(10, .16)); [ball(.012, (0, -.098, .72+i*.06), 'gold', seg=9, rows=6) for i in range(3)]
    p = (np.array(r)+np.array(l))/2
    with at(p[0], p[1]-.05, p[2]-.02):
        box(.15, .13, .13, m='gloss#e8b030', b=.004); [box(.154 if k else .03, .03 if k else .134, .135+.002*k, (0, 0, -.002-.001*k), 'cloth#c8202a', b=0) for k in range(2)]; [torus(.024, .007, (s*.024, 0, .145), 'cloth#c8202a', rot=(78, 0, s*20), seg=16, seg2=6) for s in sides()]


@asset('play', 'sled-wooden-toboggan', XM+' skate-and-extreme-sports', 'winter snow')
def _():
    for s in sides():
        tube([(s*.2, .55, .03), (s*.2, -.4, .03), (s*.2, -.6, .1), (s*.2, -.62, .24), (s*.2, -.5, .27)], .016, 'gloss#c8202a', 9, 5, flat=1.5); [rod((s*.2, y, .03), (s*.17, y, .2), .014, 'gloss#c8202a') for y in (-.3, .1, .45)]
    [box(.44, .05, .025, (0, y, .19), 'oak') for y in (-.3, .1, .45)]; [box(.085, 1.1, .018, (-.18+i*.09, .04, .215), 'wood#c89a62', b=.005) for i in range(5)]; rod((-.24, -.5, .27), (.24, -.5, .27), .016, 'oak'); rope([(-.2, -.52, .27), (-.12, -.85, .1), (0, -.95, .05), (.12, -.85, .1), (.2, -.52, .27)], .008)
    box(.42, .34, .04, (0, .3, .234), 'cloth#c8202a', b=.015); [box(.424, .04, .041, (0, .3+q*.09, .2345), 'cloth#f0e8dc', b=0) for q in (-1, 1)]


@asset('play', 'ice-skates-pair', XM+' skate-and-extreme-sports', 'winter sport rink')
def _():
    for s in sides():
        with at(s*.1, s*.03, .0, (0, 0, s*10)):
            sdf([((0, .06, .14), (0, .065, .27), .045, .052, '#ffffff'), ((0, .05, .115), (0, -.09, .09), .045, .036, '#ffffff'), ((0, -.09, .09), (0, -.13, .088), .036, .03, '#ffffff')], .025, 46, 'gloss#f8f8f4'); extr(spline([(-.165, .06), (-.13, .05), (.1, .05), (.11, .07), (-.13, .068)], 3, True), .062, m='walnut', plane='yz', b=.004); box(.045, .05, .03, (0, .075, .045), 'walnut')
            extr(spline([(-.19, .03), (-.17, .0), (.14, .0), (.15, .02), (-.16, .022), (-.18, .045)], 3, True), .004, m='chrome', plane='yz', b=0); [box(.008, .022, .035, (0, y, .018), 'chrome') for y in (-.09, .08)]
            [rod((-.02, -.055+.012*i, .137+.03*i), (.02, -.055+.012*(i+.5), .137+.03*(i+.5)), .003, 'cloth#c8202a', seg=5) for i in range(5)]; [rod((.02, -.055+.012*i, .137+.03*i), (-.02, -.055+.012*(i+.5), .137+.03*(i+.5)), .003, 'cloth#c8202a', seg=5) for i in range(5)]; [torus(.016, .003, (q*.016, .008, .285), 'cloth#c8202a', rot=(80, 0, q*20), seg=12, seg2=5) for q in sides()]; torus(.053, .01, (0, .065, .305), 'fur#f0ece4', seg=22, seg2=7)


@asset('play', 'nutcracker-soldier', XM, 'christmas toy wooden')
def _():
    r, b, g = 'gloss#c8202a', 'gloss#1f3f8a', 'gold'
    box(.18, .14, .03, m='gloss#2a6a3a', b=.006)
    for s in sides():
        cyl(.03, .16, (s*.036, 0, .04), 'gloss#f4f4f0'); cyl(.034, .07, (s*.036, 0, .035), 'black'); ball(.034, (s*.036, -.02, .045), 'black', s=(1, 1.5, .6))
        cyl(.024, .15, (s*.092, 0, .27), r); ball(.02, (s*.092, 0, .255), 'skin#f0c8a0'); cyl(.027, .025, (s*.092, 0, .275), 'gloss#f4f4f0'); lathe([(0, .02), (.035, .012), (.04, 0), (0, 0)], (s*.09, 0, .42), g, 18); [rod((s*.09+.036*math.cos(a), .036*math.sin(a), .42), (s*.09+.038*math.cos(a), .038*math.sin(a), .397), .004, g, seg=5) for a in np.arange(10)*TAU/10]
    lathe([(0, 0), (.06, 0), (.055, .05), (.07, .22), (.05, .25), (0, .25)], (0, 0, .19), r, 26); torus(.058, .009, (0, 0, .235), 'gloss#f4f4f0', seg=26, seg2=6); box(.03, .012, .025, (0, -.062, .222), g); [ball(.007, (s*.022, -.066+.004*abs(i-1), .285+i*.04), g, seg=9, rows=6) for s in sides() for i in range(3)]
    cyl(.048, .11, (0, 0, .43), 'skin#f0c8a0', seg=26, b=.012); box(.04, .02, .045, (0, -.045, .43), 'skin#f0c8a0'); box(.036, .006, .016, (0, -.056, .458), 'white', b=0); [rod((-.018+i*.009, -.0595, .458), (-.018+i*.009, -.0595, .474), .0008, 'black', seg=4) for i in range(5)]; ball(.012, (0, -.053, .497), 'skin#e8a888'); [ball(.008, (s*.02, -.046, .512), 'black', s=(1, .5, 1.2), seg=9, rows=6) for s in sides()]; [tube([(0, -.055, .483), (s*.025, -.055, .48), (s*.042, -.045, .49)], [.007, .007, .002], 'fur#f4f0e8', 7) for s in sides()]; blob(.03, (0, -.04, .425), 'fur#f4f0e8', (1.1, .6, 1.2), n=.15, sub=2); ball(.052, (0, .012, .49), 'fur#f4f0e8', s=(1.02, .85, 1.0), seg=16, rows=10)
    cyl(.052, .11, (0, 0, .54), b, r2=.06, seg=26); torus(.053, .006, (0, 0, .545), g, seg=26, seg2=6); extr(star(8, .024, .011), .008, (0, -.058, .595), g); plume([(0, -.03, .65), (0, -.03, .71), (0, -.0, .76)], .035, 10, 'leaf#c8202a', ('#c8202a', '#e85a5a'), .012, r=(.004, .002))
    rod((-.115, -.03, .2), (-.115, -.03, .5), .006, 'steel'); rod((-.115, -.03, .5), (-.115, -.03, .56), .008, 'steel', .001)


@asset('food', 'gingerbread-house', XM+' cooking-and-time-management', 'christmas candy sweet')
def _():
    g = 'food#b8743a'
    box(.42, .38, .015, m='snow', b=.004); box(.24, .2, .13, (0, 0, .015), g, b=.003); gable(.24, .2, .12, (0, 0, .145), 'food#a8642e', g, .025, .012)
    ic = 'gloss#fbfbf8'
    for s in sides():
        for i in range(12):
            ball(.008, (-.137+i*.0249, s*.127, .117), ic, seg=8, rows=5)
        tube([(s*.145, -.125, .118), (s*.145, 0, .278), (s*.145, .125, .118)], .007, ic, 7, 0); [tube([(s*.121, q*.1, .015), (s*.121, q*.1, .145)], .005, ic, 6, 0) for q in sides()]
        for i in range(5):
            for j in range(3):
                t = .2+.27*j
                lathe([(0, .008), (.008, .006), (.011, 0)], (-.11+i*.055+.012*(j % 2), -s*.125*(1-t), .13+.155*t), 'gloss'+('#e8304a', '#4ac060', '#f0c020', '#3f9ae0')[(i+j) % 4], 12, (s*52, 0, 0))
    extr(np.vstack([[(-.026, 0), (.026, 0)], [(.026*math.cos(t), .055+.026*math.sin(t)) for t in np.linspace(0, math.pi, 10)]]), .008, (0, -.102, .015), 'food#7a4420'); tube([(-.03, -.107, .015), (-.03, -.107, .07), (0, -.107, .1), (.03, -.107, .07), (.03, -.107, .015)], .004, ic, 6, 3); ball(.005, (.014, -.108, .045), 'gloss#f0c020')
    for s in sides():
        box(.045, .006, .045, (s*.075, -.101, .06), 'glow#ffd880*.7', b=0); [rod((s*.075-.024, -.105, z), (s*.075+.024, -.105, z), .003, ic, seg=6) for z in (.06, .0825, .105)]; [rod((s*.075+x, -.105, .06), (s*.075+x, -.105, .105), .003, ic, seg=6) for x in (-.024, 0, .024)]
        with at(s*.16, -.14, .015):
            rod((0, 0, 0), (0, 0, .06), .005, ic); ball(.022, (0, 0, .075), 'gloss'+('#e8304a' if s > 0 else '#4ac060'), s=(1, .4, 1))
    box(.035, .035, .08, (.06, .04, .22), g); blob(.024, (.06, .04, .3), 'gloss#fbfbf8', (1, 1, .5), n=.1, sub=2); None
