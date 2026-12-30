"""Batch 10: steampunk, underwater, wasteland, household and shop, pickups."""
from families import *  # noqa: F401,F403

SP = 'open-world-rpg puzzle-platformer 3d-action-adventure'


# ---- steampunk
@asset('buildings', 'clock-tower-steampunk', SP+' city-builder', 'brass gears victorian landmark')
def _():
    box(3.0, 3.0, .5, m='stone#7a746c', b=.03); box(2.4, 2.4, 7, (0, 0, .5), 'brick#7a4a38'); [box(.3, .3, 7.1, (s*1.12, q*1.12, .5), 'stone#8a8478', b=.02) for s in sides() for q in sides()]; [box(2.75, 2.75, .2, (0, 0, z), 'copper', b=.03) for z in (2.9, 5.2, 7.5)]
    box(2.7, 2.7, 2.6, (0, 0, 7.7), 'walnut', b=.03)
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            with at(0, -1.36, 9.0):
                cyl(1.08, .08, m='brass', axis='y', c=True, seg=44); cyl(.94, .1, m='glow#fff0c0*.8', axis='y', c=True, seg=44); [box(.05 if i % 3 else .09, .02, .16, (.8*math.sin(i*TAU/12), -.055, .8*math.cos(i*TAU/12)), 'black', (0, math.degrees(i*TAU/12), 0), c=True, b=0) for i in range(12)]; extr([(-.05, -.15), (.05, -.15), (0, .72)], .02, (0, -.065, 0), 'black', b=0, rot=(0, 40, 0)); extr([(-.06, -.15), (.06, -.15), (0, .5)], .02, (0, -.085, 0), 'black', b=0, rot=(0, -60, 0)); cyl(.08, .06, (0, -.08, 0), 'brass', axis='y', c=True)
            window(.6, 1.1, (0, -1.21, 3.5), frame='copper', lit='glow#ffd890*1.2'); [extr(gear(12, r, r*.18), .08, (x, -1.24, z), m, holes=[circ(r*.4, 16)], b=0) for x, z, r, m in ((-.45, 6.3, .5, 'brass'), (.42, 6.55, .38, 'copper'))]
    box(1.0, .1, 1.7, (0, -1.24, .5), 'walnut', b=.02); [box(1.02, .13, .07, (0, -1.24, .8+i*.6), 'brass') for i in range(3)]
    hull([(s*a, q*a, z) for s in sides() for q in sides() for a, z in ((1.55, 10.3), (.25, 12.6))], 'metal#3a6a5a'); box(3.2, 3.2, .16, (0, 0, 10.24), 'copper', b=.03); lathe([(.12, 0), (.2, .1), (.08, .3), (.03, 1.2), (0, 1.25)], (0, 0, 12.5), 'brass', 20); ball(.16, (0, 0, 13.0), 'brass', seg=18, rows=12)
    [(tube([(s*1.2, .6, 1), (s*1.6, .6, 1), (s*1.6, .6, 6.5), (s*1.6, .6, 7)], .13, 'copper', 12, 0), lathe([(.13, 0), (.22, .1), (.22, .3), (.18, .3), (.12, .1)], (s*1.6, .6, 7), 'copper', 18), [torus(.14, .03, (s*1.6, .6, z), 'brass', seg=18, seg2=6) for z in (2, 4, 6)]) for s in sides()]


@asset('scifi', 'gear-cluster-brass', SP+' factory-automation', 'steampunk cogs mechanism')
def _():
    box(1.7, .5, .12, m='walnut', b=.02); box(1.5, .06, 1.3, (0, .16, .12), 'darksteel', b=.02); [cyl(.03, .08, (s*.68, .16, z), 'brass', axis='y', c=True, seg=12) for s in sides() for z in (.22, 1.32)]
    for x, z, r, n, m, y, a in ((-.3, .62, .36, 20, 'brass', 0, 0), (.21, .84, .235, 13, 'copper', .008, 8), (.44, .46, .2, 11, 'steel', 0, 0), (-.42, 1.1, .17, 10, 'copper', -.012, 12), (.24, .84, .11, 8, 'gold', -.1, 0)):
        with node('gear_%d' % n, x, y, z):
            with at(rot=(0, a, 0)):
                k = 5 if r > .2 else 4 if r > .15 else 0
                w = [[(q*math.cos(t), q*math.sin(t)) for q, T in ((r*.68, np.linspace(j*TAU/k+.14, (j+1)*TAU/k-.14, 7)), (r*.34, np.linspace((j+1)*TAU/k-.26, j*TAU/k+.26, 5))) for t in T] for j in range(k)]
                extr(gear(n, r+.022, .044), .07, m=m, holes=w, b=0); cyl(r*.24, .11, m='darksteel', axis='y', c=True, seg=22); cyl(r*.1, .26, (0, .035, 0), 'chrome', axis='y', c=True, seg=14)
    tube([(.6, .1, 1.1), (.75, .0, 1.25), (.75, 0, .5), (.72, 0, .12)], .035, 'copper', 10); cyl(.1, .04, (.55, .1, 1.2), 'brass', axis='y', c=True, seg=26); cyl(.085, .045, (.55, .098, 1.2), 'white', axis='y', c=True, seg=26); rod((.55, .07, 1.2), (.6, .07, 1.25), .006, 'gloss#c8302a')


@asset('scifi', 'boiler-steam-pressure', SP+' factory-automation tycoon', 'steampunk furnace engine')
def _():
    c = 'copper'
    [box(.16, .16, .35, (s*.42, q*.42, 0), 'iron', b=.01) for s in sides() for q in sides()]; lathe([(0, .3), (.55, .3), (.62, .36), (.62, 1.5), (.55, 1.72), (.3, 1.9), (0, 1.95)], m=c, seg=44, sm=1); [torus(.625, .035, (0, 0, z), 'brass', seg=44, seg2=8) for z in (.42, .95, 1.48)]; [ball(.022, (.64*math.cos(a), .64*math.sin(a), z), 'brass', seg=8, rows=5) for z in (.5, .87, 1.03, 1.4) for a in np.arange(20)*TAU/20]
    with at(0, -.6, .42):
        box(.5, .1, .42, m='iron', b=.015); cyl(.13, .03, (0, -.05, .21), 'glow#ff7a20*1.6', axis='y', c=True, seg=24); torus(.14, .025, (0, -.06, .21), 'brass', axis='y', seg=26, seg2=7); [rod((x, -.075, .1), (x, -.075, .32), .009, 'iron') for x in (-.06, 0, .06)]
    for x, z, r in ((-.2, 1.22, .13), (.16, 1.2, .1)):
        y = -math.sqrt(.62**2-x*x)-.03
        cyl(r, .07, (x, y, z), 'brass', axis='y', c=True, seg=28); cyl(r*.84, .075, (x, y-.002, z), 'white', axis='y', c=True, seg=28); [box(.008, .004, r*.18, (x+r*.68*math.sin(a), y-.041, z+r*.68*math.cos(a)), 'black', (0, math.degrees(a), 0), c=True, b=0) for a in np.linspace(-2.2, 2.2, 8)]; rod((x, y-.043, z), (x+r*.5, y-.043, z+r*.3), .006, 'gloss#c8302a')
    cyl(.16, .7, (0, .1, 1.85), 'iron', seg=22); lathe([(.16, 0), (.26, .08), (.26, .16), (.2, .16), (.14, .02)], (0, .1, 2.5), 'brass', 26); tube([(.6, 0, 1.3), (.95, 0, 1.3), (.95, 0, .3), (.95, 0, 0)], .07, c, 12, 0); [torus(.075, .022, (.95, 0, z), 'brass', seg=18, seg2=6) for z in (.25, 1.05)]; torus(.13, .02, (.95, -.14, .7), 'gloss#c8302a', axis='y', seg=24, seg2=7); [rod((.95, -.14, .7), (.95+.13*math.cos(a), -.14, .7+.13*math.sin(a)), .012, 'gloss#c8302a') for a in (.5, 2.6, 4.7)]; rod((.95, -.14, .7), (.95, 0, .7), .02, 'brass'); tube([(-.6, .1, .6), (-.85, .1, .6), (-.85, .1, 1.9), (-.4, .1, 2.0)], .05, 'brass', 10, 0)


@asset('fantasy', 'top-hat-goggles', SP, 'steampunk costume wearable')
def _():
    k = 'leather#3a2a24'
    lathe([(0, .24), (.115, .24), (.118, .23), (.1, .08), (.103, .012), (.17, .012), (.175, .004), (.17, 0), (.095, 0), (.09, .1), (0, .11)], m=k, seg=44, sm=1); [torus(.17, .005, (0, 0, .008), 'brass', seg=44, seg2=6)]; lathe([(.101, .015), (.108, .016), (.106, .06), (.099, .06)], m='leather#7a4a2a', seg=40)
    for s in sides():
        with at(s*.043, -.108, .075, (-14, 0, s*20)):
            cyl(.034, .03, m='brass', axis='y', c=True, seg=28); torus(.034, .005, (0, -.016, 0), 'copper', axis='y', seg=28, seg2=7); ball(.028, (0, -.008, 0), 'gem#3ac0b0', s=(1, .45, 1), seg=22, rows=12); [ball(.0035, (.034*math.cos(a), -.02, .034*math.sin(a)), 'gold', seg=6, rows=4) for a in np.arange(6)*TAU/6]
    rod((-.012, -.121, .077), (.012, -.121, .077), .006, 'brass'); [extr(gear(9, r, r*.24), .006, tuple(p), m, 'xz', rot=(0, 0, 62), holes=[circ(r*.35, 12)], b=0) for p, r, m in (((.1, -.052, .045), .026, 'gold'), ((.107, -.028, .075), .018, 'copper'))]
    [leaf(.18, .035, (.1, .03, .05), 'leaf'+c, (0, -70+8*i, 40+i*14), droop=.25, t=.001) for i, c in enumerate(('#c8302a', '#2a6a6a'))]


@asset('creatures', 'clockwork-spider-brass', SP+' tower-defense', 'steampunk mechanical enemy')
def _():
    ball(.2, (0, .2, .34), 'brass', s=(1, 1.2, .85), seg=30, rows=18); [torus(.2*math.cos(e), .012, (0, .2+.24*math.sin(e), .34), 'copper', axis='y', seg=30, seg2=6) for e in (-.5, 0, .5)]; ball(.12, (0, -.1, .32), 'copper', seg=24, rows=14); extr(gear(12, .1, .02), .03, (0, .2, .505), 'gold', 'xy', holes=[circ(.035, 14)], b=0)
    with node('key', 0, .46, .36):
        rod((0, -.04, 0), (0, .08, 0), .014, 'steel'); [torus(.035, .011, (s*.035, .1, 0), 'steel', axis='z', seg=18, seg2=6) for s in sides()]
    [(ball(.034 if i == 0 else .02, (s*(.045+.03*i), -.205+.035*i, .34+.035*i), 'glow#ff4a20*1.6', seg=14, rows=9), torus(.036 if i == 0 else .022, .006, (s*(.045+.03*i), -.213+.035*i, .34+.035*i), 'gold', axis='y', seg=18, seg2=6)) for s in sides() for i in range(2)]; [tube([(s*.03, -.2, .25), (s*.05, -.26, .2), (s*.02, -.27, .15)], [.014, .01, .001], 'steel', 8) for s in sides()]
    for s in sides():
        for i in range(4):
            a = math.radians(-52+i*35)
            d = np.array((s*math.cos(a), math.sin(a), 0)); p0 = np.array((0, .0, .32))+d*.13; p1 = p0+d*.2+[0, 0, .22]; p2 = p1+d*.27+[0, 0, -.22]; p3 = p2+d*.08+[0, 0, -.31]
            rod(tuple(p0), tuple(p1), .018, 'brass'); rod(tuple(p1), tuple(p2), .015, 'copper'); rod(tuple(p2), tuple(p3), .012, 'steel', .002); [ball(.025, tuple(p), 'gold', seg=12, rows=8) for p in (p0, p1, p2)]


@asset('vehicles', 'monowheel-steam', SP+' physics-driving arcade-racer', 'steampunk one wheel bike')
def _():
    with node('wheel', 0, 0, .95):
        torus(.88, .06, m='rubber', axis='x', seg=60, seg2=10); torus(.8, .035, m='brass', axis='x', seg=60, seg2=8); [cyl(.02, .1, (0, .8*math.cos(a), .8*math.sin(a)), 'steel', axis='x', c=True, seg=8) for a in np.arange(36)*TAU/36]
    torus(.7, .03, (0, 0, .95), 'copper', axis='x', seg=50, seg2=8, arc_=360); [(cyl(.075, .09, (0, .755*math.cos(a), .95+.755*math.sin(a)), 'steel', axis='x', c=True, seg=20), cyl(.03, .12, (0, .755*math.cos(a), .95+.755*math.sin(a)), 'brass', axis='x', c=True, seg=14)) for a in (-1.57, .3, 2.84)]
    box(.26, .5, .09, (0, .12, .62), 'leather#6a3a22', b=.04); box(.26, .09, .4, (0, .4, .66), 'leather#6a3a22', (-14, 0, 0), b=.035); tube([(0, .45, .62), (0, .1, .56), (0, -.3, .5), (0, -.62, .6)], .03, 'copper', 10); lathe([(0, -.2), (.13, -.18), (.15, 0), (.13, .18), (0, .2)], (0, .3, .42), 'copper', 28, (0, 90, 0)); [torus(.152, .012, (x, .3, .42), 'brass', axis='x', seg=26, seg2=6) for x in (-.08, .08)]
    [tube([(s*.16, .33, .5), (s*.22, .55, .62), (s*.22, .62, .95), (s*.22, .66, 1.05)], .028, 'brass', 10) for s in sides()]; rod((0, -.45, .52), (0, -.38, 1.0), .02, 'brass'); rod((-.24, -.36, 1.02), (.24, -.36, 1.02), .014, 'brass'); [cyl(.02, .1, (s*.2, -.36, 1.02), 'leather#6a3a22', axis='x', c=True) for s in sides()]; lathe([(0, .05), (.05, .05), (.08, 0), (0, 0)], (0, -.55, .82), 'brass', 24, (90, 0, 0)); cyl(.072, .01, (0, -.555, .82), 'glow#fff0b0*1.7', axis='y', c=True); rod((0, -.42, .82), (0, -.5, .82), .015, 'brass'); [box(.1, .1, .02, (s*.17, -.3, .5), 'steel') for s in sides()]; [rod((s*.12, .25, .36), (s*.32, .45, .0), .016, 'steel') for s in (1,)]


@asset('characters', 'diver-brass-suit', SP+' survival-horror', 'steampunk underwater vintage')
def _():
    c, r, l = person(1.75, top='#a88a5a', low='#a88a5a', shoe='#4a3a2a', hair='#3a2418', hs='short', sleeve='#a88a5a', belt='leather#4a2f1c', belly=.03, stance=.14, arms=(((-.28, .02, .62), (-.33, -.1, .47)), ((.28, .02, .62), (.33, -.1, .47))))
    z = c[2]
    ball(.2, (0, 0, z+.0), 'copper', seg=36, rows=22); lathe([(.14, -.2), (.25, -.27), (.26, -.31), (.2, -.31), (.13, -.23)], (0, 0, z), 'brass', 34); torus(.165, .022, (0, 0, z-.16), 'brass', seg=32, seg2=8); [ball(.014, (.235*math.cos(a), .235*math.sin(a), z-.262), 'copper', seg=8, rows=5) for a in np.arange(12)*TAU/12]
    for a, q, rr in ((0, 0, .095), (90, 0, .065), (-90, 0, .065)):
        with at(0, 0, z, (0, 0, a)):
            cyl(rr, .05, (0, -.19, .01), 'brass', axis='y', c=True, seg=28); cyl(rr*.82, .052, (0, -.193, .01), 'gem#3a8a8a', axis='y', c=True, seg=26); [rod((x, -.222, .01-math.sqrt(max(rr**2*.6-x*x, 0))), (x, -.222, .01+math.sqrt(max(rr**2*.6-x*x, 0))), .006, 'brass') for x in (-rr*.4, 0, rr*.4)]
    tube([(.1, .15, z+.08), (.2, .3, z+.05), (.22, .35, 1.2), (.12, .26, .95)], .025, 'rubber', 10); [cyl(.09, .5, (s*.1, .24, .88), 'brass', seg=24) for s in sides()]; [ball(.09, (s*.1, .24, 1.38), 'brass', seg=22, rows=12) for s in sides()]; [box(.17, .32, .06, (s*.14, -.05, 0), 'iron', b=.02) for s in sides()]; [box(.13, .05, .09, (x, -.21, .86), 'iron', b=.01) for x in (-.15, 0, .15)]
    x, y, zz = l
    torus(.05, .008, (x, y-.02, zz+.03), 'brass', axis='x', seg=16, seg2=6); cyl(.06, .14, (x, y-.02, zz-.14), 'glow#ffd070*1.3', seg=18); [cyl(.07, .02, (x, y-.02, zz-.15+q), 'brass', seg=20) for q in (0, .15)]


@asset('tools', 'pressure-gauge-valve-panel', SP+' factory-automation escape-room-and-hidden-object', 'steampunk pipes puzzle wall')
def _():
    box(1.4, .08, 1.0, m='walnut', b=.015); [box(.06, .1, 1.02, (s*.69, 0, -.01), 'brass', b=.01) for s in sides()]
    [tube([p for p in q], .035, m, 12, 0) for q, m in (([(-.55, -.09, .0), (-.55, -.09, .55), (-.2, -.09, .55), (-.2, -.09, 1.0)], 'copper'), ([(.1, -.09, 0), (.1, -.09, .3), (.5, -.09, .3), (.5, -.09, 1.0)], 'brass'), ([(-.2, -.09, .55), (.5, -.09, .55)], 'copper'))]; [torus(.038, .014, p, 'gold', axis=a, seg=16, seg2=6) for p, a in (((-.55, -.09, .12), 'z'), ((-.4, -.09, .55), 'x'), ((-.2, -.09, .9), 'z'), ((.1, -.09, .1), 'z'), ((.5, -.09, .9), 'z'), ((.1, -.09, .55), 'x'))]
    for x, z, r, a in ((-.2, .72, .13, .9), (.16, .8, .15, -.6), (-.55, .82, .1, .2)):
        cyl(r, .06, (x, -.13, z), 'brass', axis='y', c=True, seg=32); cyl(r*.86, .064, (x, -.131, z), 'gloss#f4ecd4', axis='y', c=True, seg=30); [box(.007, .003, r*.16, (x+r*.7*math.sin(q), -.164, z+r*.7*math.cos(q)), 'gloss#c8302a' if q > 1.4 else 'black', (0, math.degrees(q), 0), c=True, b=0) for q in np.linspace(-2.2, 2.2, 11)]; rod((x, -.167, z), (x+r*.6*math.sin(a), -.167, z+r*.6*math.cos(a)), .005, 'black', .002); cyl(.012, .012, (x, -.167, z), 'gold', axis='y', c=True)
    for i, (x, z, r) in enumerate(((-.55, .35, .1), (.32, .3, .11))):
        with node('valve_%d' % i, x, -.19, z):
            torus(r, .014, m='gloss#c8302a', axis='y', seg=28, seg2=8); [rod((0, 0, 0), (r*math.cos(a), 0, r*math.sin(a)), .009, 'gloss#c8302a') for a in np.arange(5)*TAU/5]; cyl(.022, .1, (0, .04, 0), 'brass', axis='y', c=True)
    with node('lever', -.2, -.06, .22):
        box(.12, .05, .26, (0, 0, -.13), 'darksteel', b=.006); rod((0, -.02, 0), (0, -.13, .16), .013, 'steel'); ball(.028, (0, -.14, .175), 'gloss#1a1a1e', seg=14, rows=9)
    [ball(.022, (.52+.0*i, -.05, .12+.0*i), 'glow#5aff8a*1.5', seg=12, rows=8) for i in range(1)]; ball(.022, (.6, -.05, .12), 'glow#ff5a3a*1.5', seg=12, rows=8)


@asset('home', 'edison-bulb-lamp', SP+' life-sim', 'steampunk pipe light desk')
def _():
    lathe([(0, 0), (.09, 0), (.095, .012), (.08, .025), (0, .025)], m='walnut', seg=30); tube([(0, 0, .02), (0, 0, .16), (0, 0, .3), (.12, 0, .3)], .013, 'iron', 10, 0); [torus(.014, .008, p, 'brass', axis=a, seg=14, seg2=6) for p, a in (((0, 0, .05), 'z'), ((0, 0, .15), 'z'), ((.05, 0, .3), 'x'))]; ball(.02, (0, 0, .3), 'iron', seg=14, rows=9); ball(.02, (.12, 0, .3), 'iron', seg=14, rows=9)
    cyl(.018, .04, (.12, 0, .255), 'brass', seg=18); lathe([(.013, 0), (.018, -.015), (.034, -.05), (.036, -.075), (.024, -.1), (0, -.11)][::-1], (.12, 0, .256), 'glass', 28, sm=2); tube([(.12+.013*math.cos(i*TAU/6), .013*math.sin(i*TAU/6), .235 if i % 2 else .175) for i in range(7)], .0016, 'glow#ffb040*2.4', 5, 0); torus(.028, .004, (0, -.02, .1), 'gloss#c8302a', axis='y', seg=18, seg2=5); [rod((0, -.02, .1), (.028*math.cos(a), -.02, .1+.028*math.sin(a)), .003, 'gloss#c8302a') for a in (0, 1.57, 3.14, 4.71)]; rod((0, 0, .1), (0, -.02, .1), .005, 'brass')


@asset('tools', 'pocket-watch-open', SP+' escape-room-and-hidden-object visual-novel', 'gold time antique chain')
def _():
    g = 'gold'
    with at(0, 0, .008):
        lathe([(0, -.008), (.02, -.008), (.028, 0), (.027, .006), (.0245, .007), (.024, .0045), (0, .0045)], m=g, seg=44); cyl(.0235, .001, (0, 0, .005), 'gloss#f8f2e0', seg=40); [box(.0012, .004, .0004, (.019*math.sin(i*TAU/12), .019*math.cos(i*TAU/12), .006), 'black', (0, 0, -i*30), b=0) for i in range(12)]; box(.0014, .014, .0004, (0, .006, .0065), 'black', b=0); box(.0018, .01, .0004, (.004, -.0015, .0065), 'black', (0, 0, 70), b=0); cyl(.0015, .001, (0, 0, .0063), g); torus(.007, .0004, (0, -.011, .006), 'black', seg=20, seg2=4)
        cyl(.004, .006, (0, .028, 0), g, axis='y'); torus(.006, .0012, (0, .039, 0), g, seg=20, seg2=6)
        with node('lid', -.028, 0, .003, (0, -105, 0)):
            lathe([(0, .006), (.018, .005), (.028, 0), (.026, 0), (.017, .003), (0, .004)], (.028, 0, 0), g, 44); extr(star(6, .013, .007), .0008, (.028, 0, .0055), 'copper', 'xy', b=0)
    [torus(.0032, .0008, (.004+.0052*i, .044+.012*math.sin(i*.5), .0032), g, rot=(90*(i % 2)*.6, 20, math.degrees(.5*math.cos(i*.5))), seg=12, seg2=5) for i in range(14)]


# ---- underwater
UW = 'open-world-adventure survival-crafting fishing'


@asset('vehicles', 'bathysphere-diving-bell', UW, 'underwater submarine deep sea')
def _():
    y_ = 'paint#e0a820'
    ball(.9, (0, 0, 1.25), y_, seg=48, rows=30); [torus(.9*math.cos(e), .03, (0, 0, 1.25+.9*math.sin(e)), 'steel', seg=48, seg2=7) for e in (-.55, .55)]
    for a, r in ((0, .42), (72, .24), (-72, .24)):
        with at(0, 0, 1.25, (0, 0, a)):
            k = -math.sqrt(.9**2-r*r)
            cyl(r, .12, (0, k, 0), 'steel', axis='y', c=True, seg=36); ball(r*.86, (0, k-.03, 0), 'gem#6ac0d8', s=(1, .35, 1), seg=30, rows=16); [cyl(.022, .03, (r*.93*math.cos(q), k-.06, r*.93*math.sin(q)), 'brass', axis='y', c=True, seg=8) for q in np.arange(12)*TAU/12]
    cyl(.32, .14, (0, 0, 2.1), 'steel', seg=32); torus(.13, .02, (0, 0, 2.3), 'gloss#c8302a', seg=24, seg2=7); [rod((0, 0, 2.3), (.13*math.cos(a), .13*math.sin(a), 2.3), .014, 'gloss#c8302a') for a in (0, 2.1, 4.2)]; rod((0, 0, 2.2), (0, 0, 2.32), .025, 'steel'); [tube([(s*.5, .3, 1.85), (s*.45, .2, 2.4), (0, 0, 2.75)], .02, 'steel', 6, 0) for s in sides()]; torus(.09, .025, (0, 0, 2.83), 'steel', axis='y', seg=20, seg2=8)
    [rod((.6*math.cos(a), .6*math.sin(a), .75), (.95*math.cos(a), .95*math.sin(a), .08), .05, 'steel') for a in np.arange(4)*TAU/4+.785]; torus(.95, .06, (0, 0, .08), 'steel', seg=40, seg2=9); [(cyl(.12, .16, (s*.62, -.72, 1.88), 'gunmetal', axis='y', c=True, seg=22), cyl(.1, .02, (s*.62, -.81, 1.88), 'glow#fff8dc*2', axis='y', c=True, seg=22), rod((s*.5, -.5, 1.8), (s*.62, -.7, 1.88), .025, 'steel')) for s in sides()]; [cyl(.12, .7, (s*.98, .1, .9), 'steel', seg=20) for s in sides()]


@asset('nature', 'giant-clam-pearl', UW+' puzzle-platformer', 'underwater shell treasure')
def _():
    n = 11
    def shell(u, v):
        a = (u-.5)*2.7
        r = v*(1+.07*math.cos((u-.5)*TAU*n/2*1.0))
        rib = math.cos((u-.5)*TAU*n/2)
        return (.62*r*math.sin(a), .34-.78*r*math.cos(a)+.0, .27*math.sin(min(1, v)*math.pi*.62)+.035*rib*v+.0)
    with at(0, 0, .3, (180, 0, 0)):
        with at(0, 0, 0):
            sheet(lambda u, v: (shell(u, v)[0], -shell(u, v)[1], shell(u, v)[2]), 66, 14, 'ceramic#b8a0c8', .03)
    with node('lid', 0, .34, .34, (-38, 0, 0)):
        with at(0, -.34, 0):
            sheet(shell, 66, 14, 'ceramic#b8a0c8', .03)
    tube([(.52*math.sin(a), .3-.62*math.cos(a), .27+.03*math.sin(a*13)) for a in np.linspace(-1.3, 1.3, 40)], .055, 'skin#e07ab0', 10, 2); ball(.42, (0, .02, .2), 'skin#e8a0b8', s=(1, .9, .22), seg=30, rows=12); ball(.13, (0, -.1, .38), 'gloss#fbf6f0', seg=32, rows=20)
    rock(1.3, 1.0, .16, (0, 0, -.03), 'stone#7a8a8a', sub=2); [tube([(x, y, .02), (x+.04, y, .2), (x-.03, y-.02, .38), (x+.03, y, .52)], [.02, .03, .025, .003], 'leaf#4a8a5a', 6, flat=.3) for x, y in ((-.62, .2), (-.55, .33), (.62, .25), (.55, -.3))]


@asset('nature', 'kelp-forest-tall', UW, 'underwater seaweed ocean')
def _():
    rock(1.5, 1.2, .3, (0, 0, -.05), 'stone#6a7470', sub=3); rock(.6, .5, .4, (.5, .3, 0), 'stone#6a7470', sub=2)
    for i in range(7):
        x, y = .5*math.cos(i*2.4)*math.sqrt(i/6), .4*math.sin(i*2.4)*math.sqrt(i/6)
        H = rand(2.0, 3.4)
        p = [(x+.13*math.sin(t*5+i)*t, y+.1*math.cos(t*4+i*2)*t, .15+H*t) for t in np.linspace(0, 1, 12)]
        tube(p, .018, 'leaf#5a6a2a', 7, 2)
        for k in range(int(H*8)):
            t = .08+.92*k/(H*8); q = np.array([np.interp(t, np.linspace(0, 1, 12), [w[j] for w in p]) for j in range(3)]); a = k*137
            ball(.026, tuple(q+[.03*math.cos(math.radians(a)), .03*math.sin(math.radians(a)), 0]), 'gloss#a89a3a', s=(1, 1, 1.4), seg=8, rows=6); leaf(rand(.32, .5), .09, tuple(q+[.03*math.cos(math.radians(a)), .03*math.sin(math.radians(a)), .02]), 'leaf', (0, -rand(15, 50), a), droop=.35, t=.0, fold=.08, tint=('#5a7a2a', '#a8a03a'))
    [fish_at(*q) for q in ((.55, -.35, 1.2, 40), (-.5, -.4, 1.9, -30), (-.35, .5, .9, 100))]


def fish_at(x, y, z, a, c='#f0a030', L=.22):
    with at(*(x, y, z), (0, 0, a), L):
        fish(1, [(.02, .03, 0, 0), (.09, .2, .3, 0), (.07, .16, .6, 0), (.02, .05, 1, 0)], m='scale'+c, fin='leaf#e06a20', eye=.05)


@asset('nature', 'sea-anemone-cluster', UW, 'underwater reef clown fish')
def _():
    rock(1.1, .9, .28, (0, 0, -.04), 'stone#7a7a80', sub=3)
    for x, y, r, c, t2 in ((-.2, .05, .17, '#c85a9a', '#f8c0e0'), (.24, .1, .14, '#5a9a7a', '#c8f0b0'), (.06, -.26, .12, '#d8803a', '#f8e0a0')):
        with at(x, y, .16):
            lathe([(0, 0), (r*.8, 0), (r*.75, .1), (r, .17), (r*.8, .19), (0, .17)], m='skin'+c, seg=24)
            for i in range(34):
                q = math.sqrt((i+.5)/34)*r*.95; a = i*2.4; w = rand(-.3, .3); d = np.array((math.cos(a+w), math.sin(a+w)))*q
                h = rand(.16, .24); tube([(d[0], d[1], .16), (d[0]*1.25, d[1]*1.25, .16+h*.55), (d[0]*1.7, d[1]*1.7, .16+h)], [.013, .012, .01], 'skin'+c, 6, 2); ball(.0155, (d[0]*1.7, d[1]*1.7, .16+h), 'skin'+t2, seg=8, rows=6)
    fish_at(-.05, -.18, .55, 60, '#f07820', .16); fish_at(.35, -.1, .5, -20, '#f07820', .13)


@asset('nature', 'hydrothermal-vent-smoker', UW+' space-exploration', 'deep sea volcanic underwater')
def _():
    rock(2.0, 1.7, .5, (0, 0, -.08), 'stone#3a3634', sub=3)
    for x, y, h, r in ((0, .1, 1.9, .28), (-.5, -.1, 1.15, .2), (.48, -.05, .85, .18), (.2, -.5, .5, .14)):
        for i in range(int(h/.2)):
            z = .2+i*.2*(h/(int(h/.2)*.2)); q = r*(1.15-.5*(z/h))*rand(.9, 1.12)
            rock(q*2.1, q*2.1, .34, (x+rand(-.03, .03), y+rand(-.03, .03), z-.1), 'stone'+pick('#4a4440', '#6a5644', '#7a5a3a'), sub=1)
        cyl(r*.45, .06, (x, y, h+.12), 'glow#ff6a1a*1.5', seg=12); [blob(r*(.38+.13*k), (x+.05*k*math.sin(k+x), y+.04*k, h+.28+k*.2), 'plaster#4a4a50', n=.35, sub=2) for k in range(4)]
    for i in range(20):
        a = rand(0, 6.28); q = rand(.55, .9); x, y = q*math.cos(a), q*.85*math.sin(a); h = rand(.25, .5)
        tube([(x, y, .05), (x*1.05, y*1.05, h*.6), (x*1.08, y*1.08, h)], .018, 'bone', 7); lathe([(0, 0), (.016, .005), (.024, .05), (0, .07)], (x*1.08, y*1.08, h-.01), 'gloss#d8302a', 9)


@asset('fantasy', 'trident-coral-golden', UW+' open-world-rpg', 'underwater sea king weapon')
def _():
    g = 'gold'
    rock(.55, .5, .25, (0, 0, -.02), 'stone#6a8088', sub=3); rod((0, 0, .1), (0, 0, 1.7), .022, g, .019); [torus(.022, .008, (0, 0, z), 'gloss#2a9a9a', seg=18, seg2=6) for z in (.6, .7, 1.1, 1.2, 1.6)]; None
    lathe([(0, 0), (.03, 0), (.05, .05), (.03, .1), (0, .1)], (0, 0, 1.68), g, 22); ball(.032, (0, -.035, 1.73), 'gem#2ac0c0', seg=18, rows=12)
    for x in (-1, 0, 1):
        if x:
            tube([(0, 0, 1.76), (x*.1, 0, 1.77), (x*.16, 0, 1.86), (x*.15, 0, 2.02)], [.018, .018, .017, .014], g, 10, 5)
        z0 = 2.0 if x else 1.75; z1 = 2.2 if x else 2.34
        if not x: rod((0, 0, 1.76), (0, 0, 2.14), .017, g)
        extr([(-.0, 0), (.012, 0), (.012, .04), (.038, .02), (0, .17), (-.038, .02), (-.012, .04), (-.012, 0)], .014, (x*.15, 0, z1-.17), g, b=.003)
    [tube([(x, y, .12), (x*1.4, y*1.4, .3), (x*1.5+.05, y*1.6, .45)], [.02, .017, .012], 'plaster#e85a6a', 8) for x, y in ((.12, .06), (-.13, .04), (.02, -.14))]; [tube([(x*1.4, y*1.4, .3), (x*1.8, y*1.4, .42)], [.015, .01], 'plaster#e85a6a', 8) for x, y in ((.12, .06), (-.13, .04), (.02, -.14))]; extr(star(5, .07, .03), .02, (.16, -.13, .2), 'gloss#f0a040', rot=(-40, 0, 20))


@asset('vehicles', 'underwater-scooter-diver', UW, 'sea propulsion electric')
def _():
    y = 'plastic#e8b020'
    with at(0, 0, .22):
        lathe([(0, -.42), (.06, -.41), (.13, -.34), (.15, -.2), (.15, .1), (.11, .24), (.05, .28), (0, .28)], m=y, seg=34, rot=(-90, 0, 0), sm=1); [torus(.152, .008, (0, q, 0), 'black', axis='y', seg=34, seg2=6) for q in (-.2, .08)]; cyl(.075, .02, (0, -.395, 0), 'glow#e8faff*1.7', axis='y', c=True, seg=24)
        lathe([(.2, 0), (.215, .01), (.21, .14), (.19, .14), (.185, .01), (.2, 0)], (0, .22, 0), 'black', 38, (-90, 0, 0)); [beam((.1*math.cos(a), .2, .1*math.sin(a)), (.19*math.cos(a), .28, .19*math.sin(a)), .03, .012, 'black') for a in np.arange(4)*TAU/4+.785]
        with node('propeller', 0, .29, 0):
            cyl(.03, .06, m='chrome', axis='y', c=True); [box(.13, .008, .05, (.08*math.cos(a), 0, .08*math.sin(a)), 'chrome', (0 if a == 0 else 0, -math.degrees(a), 0), c=True, b=.003) for a in np.arange(3)*TAU/3]
        for s in sides():
            tube([(s*.13, -.02, .06), (s*.24, -.0, .1), (s*.27, .1, .08), (s*.25, .14, .02), (s*.15, .08, .0)], .015, 'black', 9); box(.03, .02, .02, (s*.27, .06, .115), 'gloss#d8302a', b=.004); beam((s*.13, -.1, -.05), (s*.22, .0, -.21), .1, .012, y, (0, 1, 0))
        box(.09, .06, .02, (0, .02, .145), 'black', b=.005); box(.07, .04, .004, (0, .02, .164), 'glow#4affa0*1.2', b=0)


@asset('creatures', 'lobster-red-ocean', UW, 'sea crustacean claws')
def _():
    r = 'gloss#c82a1c'
    loft([np.c_[x*w, np.full(len(x), y), .1+z*h] for x, z in [np.array(circ(1, 18)).T] for y, w, h in ((-.27, .02, .02), (-.22, .05, .045), (-.1, .08, .07), (.02, .085, .07), (.06, .07, .06))], r)
    for i in range(6):
        y = .07+i*.055; w = .075-.007*i
        loft([np.c_[x*w*q, np.full(len(x), y+d), .1-.006*i+z*w*.72*q] for x, z in [np.array(circ(1, 16)).T] for d, q in ((0, .86), (.02, 1), (.058, .95), (.062, .8))], r); [tube([(s*w*.85, y+.03, .085-.006*i), (s*(w+.02), y+.045, .06-.004*i)], [.01, .002], r, 6) for s in sides()]
    [leaf(.13, .08, (0, .4, .065), r, (0, -4, 90+q*32), droop=.05, t=.01, fold=.03) for q in (-2, -1, 0, 1, 2)]
    for s in sides():
        tube([(s*.05, -.17, .09), (s*.15, -.22, .1), (s*.17, -.32, .1), (s*.15, -.38, .1)], [.017, .02, .02, .024], r, 10, 5); big = 1.0 if s > 0 else .82
        with at(*(s*.15, -.38, .1), (0, 0, s*-8), big):
            sdf([((0, -.03, 0), (0, -.13, 0), .035, .06, '#ffffff'), ((s*.03, -.16, 0), (s*.02, -.28, .0), .035, .008, '#ffffff'), ((-s*.04, -.15, 0), (-s*.035, -.25, .0), .022, .007, '#ffffff')], .01, 44, r)
        [tube([(s*.06, -.12+i*.045, .08), (s*.17, -.14+i*.07, .13), (s*.24, -.14+i*.09, .01)], [.011, .01, .003], r, 7) for i in range(4)]; tube([(s*.02, -.25, .11), (s*.1, -.45, .22), (s*.3, -.5, .3), (s*.45, -.3, .3)], [.007, .005, .003, .001], r, 6); rod((s*.025, -.23, .13), (s*.04, -.265, .155), .006, r); ball(.012, (s*.042, -.27, .16), 'black', seg=10, rows=7)


@asset('nature', 'nautilus-shell-spiral', UW, 'sea fossil spiral beach')
def _():
    n = 60
    P, R = [], []
    for i in range(n):
        t = i/(n-1)*TAU*2.4
        q = .012*math.exp(.17*t)
        P.append((-q*1.35*math.cos(t), 0, q*1.35*math.sin(t))); R.append(q*.78)
    lo = min(p[2]-r for p, r in zip(P, R))
    V = [(p[0], p[1], p[2]-lo) for p in P]
    tube(V, R, 'gloss#f0e4d0', 22, 0, flat=1) ; d = np.array(V[-1])-V[-2]; d /= np.linalg.norm(d)
    for i in range(22, n-6, 2):
        a, b = np.array(V[i]), np.array(V[i+1]); u = (b-a)/np.linalg.norm(b-a); c0 = np.array((0, 0, -lo)); o = a-c0; o /= np.linalg.norm(o)
        for s in sides():
            tube([a+(o*math.cos(q)+np.array((0, s, 0))*math.sin(q))*R[i]*1.012+u*.012*math.sin(q*2) for q in np.linspace(.0, 1.9, 7)], [R[i]*k for k in (.1, .11, .1, .09, .07, .05, .01)], 'gloss#a8502a', 6, 2, flat=.5)
    e = np.array(V[-1]); ball(R[-1]*.9, tuple(e+d*.003), 'gloss#e8c8b0', s=(1, 1, 1), seg=24, rows=14); [tube([tuple(e+d*.02+np.array((0, math.cos(a), 0))*.02), tuple(e+d*.07+np.array((0, math.cos(a), 0))*.035+[0, 0, .01*math.sin(a)]), tuple(e+d*.11+np.array((0, math.cos(a), 0))*.03+[0, 0, -.02+.02*math.sin(a)])], [.008, .007, .001], 'skin#e8a080', 7) for a in np.arange(9)*TAU/9]
    [(ball(.011, tuple(e+[0, s*R[-1]*.86, .035]), 'white', seg=12, rows=8), ball(.006, tuple(e+[0, s*(R[-1]*.86+.008), .035]), 'black', seg=8, rows=6)) for s in sides()]


@asset('nature', 'conch-shell-beach-set', UW+' life-sim', 'seashell sand starfish summer')
def _():
    sheet(lambda u, v: ((u-.5)*.6, (v-.5)*.45, .012+.006*math.sin(u*14)*math.sin(v*11)), 24, 18, 'sand', .02); n = 44
    with at(-.08, .02, .06, (0, 78, 25)):
        P, R = [], []
        for i in range(n):
            t = i/(n-1); a = t*TAU*4.5; q = .003+.036*t**1.7
            P.append((q*math.cos(a), q*math.sin(a), .13-.2*t**1.15)); R.append(.004+.034*t**1.6)
        tube(P, R, 'gloss#f0c8a8', 14, 0); [rod(tuple(np.array(P[i])*[1, 1, 1]), tuple(np.array(P[i])+np.array((math.cos(i/(n-1)*TAU*4.5), math.sin(i/(n-1)*TAU*4.5), .15))*R[i]*1.75), R[i]*.42, 'gloss#e8a888', .001, 7) for i in range(18, n, 2)]
        t = np.array(P[-1]); loft([[(t[0]+(.026+.0*z)*math.cos(q)*w, t[1]+.02*math.sin(q)*w, z) for q in np.arange(16)*TAU/16] for z, w in ((-.06, 1.3), (-.09, 1.5), (-.13, .9), (-.16, .2))], 'gloss#f08a90')
    with at(.13, -.08, .018, (0, 0, 20)):
        sheet(lambda u, v: (.075*v*math.sin((u-.5)*2.4)*(1+.03*math.cos(u*TAU*9)), .075*v*math.cos((u-.5)*2.4)-.03, .024*math.sin(v*2.6)+.0035*v*math.cos(u*TAU*9)), 54, 9, 'gloss#e8907a', .004); [box(.035, .014, .008, (0, -.032, 0), 'gloss#e8907a', b=.003)]
    extr(star(5, .06, .024), .018, (.17, .1, .024), 'plaster#e8803a', 'xy', b=.007); [ball(rand(.008, .016), (rand(-.25, .25), rand(-.18, .18), .018), 'gloss'+pick('#8a8a90', '#d8d0c8', '#a87a6a'), s=(1, .8, .5), seg=10, rows=6) for _ in range(12)]
    lathe([(0, .055), (.006, .045), (.004, .042), (.011, .03), (.009, .027), (.017, .012), (.013, .004), (0, 0)], (.0, -.14, .03), 'gloss#c8905a', 18, (80, 0, 40))


# ---- wasteland
PA = 'extraction-shooter survival-crafting open-world-rpg'


@asset('buildings', 'scrap-barricade-gate', PA+' tower-defense', 'post apocalypse wall junk')
def _():
    for s in sides():
        for i in range(4):
            box(.62, .05, rand(2.0, 2.7), (s*(.95+i*.58), rand(-.05, .05), 0), pick('rust', 'metal#6a7a7a', 'rust', 'paint#5a7a8a'), (rand(-3, 3), rand(-4, 4), 0), b=.01)
        rod((s*.72, .1, 0), (s*.72, .1, 3.0), .08, 'rust'); rod((s*2.9, .15, 0), (s*2.9, .15, 2.6), .06, 'rust'); beam((s*1.0, .1, .9), (s*3.0, .1, 1.1), .08, .14, 'driftwood'); beam((s*1.0, .12, 1.9), (s*3.0, .1, 1.6), .08, .14, 'driftwood'); beam((s*1.8, .1, 1.5), (s*1.9, 1.2, 0), .1, .1, 'driftwood', (1, 0, 0))
        [torus(.3, .11, (s*(1.4+k*.62), -.34, .12+.0*k), 'tyre', seg=26, seg2=9) for k in range(2)]; torus(.3, .11, (s*1.65, -.36, .34), 'tyre', seg=26, seg2=9); [rod((s*(1.0+i*.45), 0, 2.2), (s*(1.05+i*.45), -.35, 2.75), .02, 'steel', .003) for i in range(5)]
        pts = [(s*(.7+2.3*t), .0+.12*math.cos(t*60), 2.7+.12*math.sin(t*60)) for t in np.linspace(0, 1, 100)]; tube(pts, .007, 'rust', 4, 0)
    with node('gate', -.62, 0, .1, (0, 0, -24)):
        [box(.06, .05, 2.1, (x, 0, 0), 'rust') for x in (.03, 1.2)]; [box(1.2, .05, .06, (.62, 0, z), 'rust') for z in (0, 1.0, 2.04)]; [rod((.06+i*.19, 0, .05), (.06+i*.19, 0, 2.05), .014, 'rust') for i in range(7)]; box(.9, .03, .7, (.62, -.04, 1.15), 'paint#c8a020', (0, 4, 0), b=.005); text('KEEP OUT', .13, (.62, -.062, 1.42), 'black', rot=(0, 4, 0), t=.01)
    box(1.7, .1, .25, (0, .05, 2.85), 'driftwood', (0, 2, 0)); ball(.13, (0, -.05, 3.2), 'bone', s=(.85, 1, 1), seg=18, rows=12); [ball(.036, (s*.045, -.155, 3.2), 'black', seg=10, rows=7) for s in sides()]


@asset('tools', 'gas-mask-respirator', PA+' military-fps', 'post apocalypse filter wearable')
def _():
    k = 'rubber#3a3e38'
    V = sdf([((0, .02, .2), None, (.1, .11, .13), 0, '#ffffff'), ((0, -.08, .13), (0, -.12, .115), .05, .042, '#ffffff'), ((0, -.02, .1), None, (.065, .07, .06), 0, '#ffffff')], .02, 64, k)
    for s in sides():
        y = front(V, s*.045, .215)
        with at(s*.045, y+.006, .215, (0, 0, s*18)):
            cyl(.038, .02, m='gunmetal', axis='y', c=True, seg=28); cyl(.031, .023, (0, -.001, 0), 'gem#c8a040', axis='y', c=True, seg=26)
        with at(s*.055, -.1, .1, (0, 0, s*42)):
            cyl(.036, .05, (0, -.03, 0), 'metal#5a6a4a', axis='y', c=True, seg=28); [torus(.036, .003, (0, -.015-.013*i, 0), 'black', axis='y', seg=26, seg2=5) for i in range(3)]; [cyl(.004, .003, (.02*math.cos(a), -.0555, .02*math.sin(a)), 'black', axis='y', c=True, seg=7) for a in np.arange(8)*TAU/8]
        [tube([(s*.09, .0, z), (s*.108, .06, z+.005), (s*.07, .125, z+.01), (0, .138, z+.01)], .006, 'black', 7, flat=2.2) for z in (.17, .25)]; box(.012, .02, .02, (s*.103, .015, .24), 'chrome', b=.003)
    cyl(.026, .02, (0, -.165, .115), 'gunmetal', axis='y', c=True, seg=22); [rod((x, -.177, .102), (x, -.177, .128), .002, 'black') for x in (-.012, -.004, .004, .012)]


@asset('vehicles', 'scrap-buggy-armoured', PA+' vehicular-combat rally-and-off-road', 'post apocalypse car spikes')
def _():
    r = 'rust'
    [(wheel(.48 if y > 0 else .42, .34, (s*.98, y, .48 if y > 0 else .42), rim='rust', spokes=6, side=s)) for s in sides() for y in (-1.45, 1.25)]
    box(1.3, 3.2, .16, (0, -.05, .5), 'gunmetal', b=.02); hull([(s*a, y, z) for s in sides() for a, y, z in ((.62, -2.0, .55), (.62, -1.0, .55), (.5, -1.95, .85), (.62, -.85, 1.05), (.66, .5, 1.0), (.66, .5, .55))], 'paint#8a4a2a', .02); box(1.0, .8, .5, (0, 1.2, .66), 'gunmetal', b=.03); [box(.12, .7, .14, (s*.3, 1.2, 1.16), 'steel', b=.02) for s in sides()]; [cyl(.05, .3, (s*(.3), 1.0+i*.2, 1.25), 'chrome', rot=(0, s*35, 0)) for s in sides() for i in range(3)]
    for s in sides():
        tube([(s*.62, -.75, 1.0), (s*.55, -.35, 1.75), (s*.55, .45, 1.78), (s*.62, .75, 1.0)], .035, r, 9, 0); beam((s*.68, -.8, .62), (s*.68, .6, .62), .04, .5, pick('metal#5a6a6a', r), (0, 0, 1)); [rod((s*.68, -.6+i*.35, .85), (s*.95, -.65+i*.35, .95), .03, 'steel', .003) for i in range(4)]; tube([(s*.4, 1.6, .75), (s*.55, 1.9, .8), (s*.55, 2.1, 1.3)], .05, 'chrome', 9); cyl(.11, .1, (s*.4, -2.03, .72), 'black', axis='y', c=True, seg=20); cyl(.095, .02, (s*.4, -2.085, .72), 'glow#fff0c0*1.5', axis='y', c=True, seg=20)
    [rod((-.55, y, z), (.55, y, z), .035, r) for y, z in ((-.35, 1.75), (.45, 1.78))]; [rod((x, -.35, 1.76), (x, .45, 1.79), .012, r) for x in np.arange(-.45, .5, .15)]; [rod((x, -.72, 1.05), (x*.9, -.36, 1.74), .01, r) for x in np.arange(-.45, .5, .15)]; box(1.7, .12, .2, (0, -2.12, .45), r, b=.02); [rod((-.75+i*.25, -2.15, .55), (-.75+i*.25, -2.55, .6), .045, 'steel', .003) for i in range(7)]; box(.45, .45, .12, (0, .15, .85), 'leather#3a2a20', b=.04); box(.45, .12, .6, (0, .42, .9), 'leather#3a2a20', (-10, 0, 0), b=.04)
    rod((.45, .45, 1.8), (.45, .55, 2.9), .01, 'steel'); extr([(0, 0), (.5, .04), (.38, .14), (.5, .26), (0, .3)], .012, (.45, .54, 2.55), 'cloth#a82a20', b=0); rod((0, .1, 1.8), (0, .1, 1.95), .04, 'gunmetal'); [rod((s*.05, .3, 2.02), (s*.05, -.7, 2.02), .025, 'gunmetal') for s in sides()]; box(.2, .35, .16, (0, .15, 1.94), 'gunmetal', b=.02)


@asset('city', 'burning-barrel-fire', PA+' open-world-crime-sandbox', 'street oil drum flame warmth')
def _():
    lathe([(0, .02), (.28, .02), (.29, 0), (.29, .28), (.3, .29), (.29, .3), (.29, .57), (.3, .58), (.29, .59), (.29, .88), (.275, .88), (.275, .6), (0, .58)], m='rust', seg=38); torus(.285, .014, (0, 0, .88), 'rust', seg=38, seg2=7); [box(.05, .02, .1, (.288*math.sin(a), -.288*math.cos(a), .14+.0*a), 'glow#ff7a20*1.5', (0, 0, math.degrees(a)), b=.004) for a in np.arange(8)*TAU/8]; cyl(.27, .1, (0, 0, .6), 'black', seg=26)
    [rod((.18*math.cos(a), .18*math.sin(a), .65), (-.12*math.cos(a+.6), -.12*math.sin(a+.6), 1.05), .03, 'bark#3a2a20') for a in np.arange(5)*TAU/5]; flame(.75, .17, (0, 0, .68)); [flame(.45, .1, (.13*math.cos(a), .13*math.sin(a), .68), n=3) for a in (.4, 2.5, 4.6)]; [ball(.008, (rand(-.2, .2), rand(-.2, .2), rand(1.2, 1.7)), 'glow#ffa030*2', seg=6, rows=4) for _ in range(10)]; box(.3, .4, .15, (.55, .1, 0), 'brick#8a5a48', (0, 0, 20)); [rod((.45, -.3+i*.08, .04), (.85, -.35+i*.08, .04), .035, 'driftwood') for i in range(3)]


@asset('buildings', 'ruined-building-corner', PA+' tactical-fps', 'post apocalypse rubble destroyed')
def _():
    c, b = 'concrete#a8a49a', 'brick#8a5a4a'
    box(4.4, 4.4, .12, m='concrete#8a8880')
    prof = [(-2, 0), (2, 0), (2, 5.6), (1.5, 5.2), (1.1, 4.5), (.5, 4.3), (.2, 3.4), (-.5, 3.2), (-.9, 2.3), (-1.5, 2.1), (-2, 1.2)]
    wins = [rrect(.8, 1.2, .01, 1, x=1.2, y=1.5), rrect(.8, 1.1, .01, 1, x=1.2, y=3.6), rrect(.8, 1.2, .01, 1, x=-.4, y=1.5)]
    w2 = [np.array(w)*[-1, 1] for w in wins]
    extr(np.array(prof), .28, (0, 1.9, .1), b, b=0, holes=[np.array(w) for w in wins]); extr(np.array(prof)*[-1, 1], .28, (1.9, 0, .1), b, 'yz', b=0, holes=[w[::-1] for w in w2])
    [box(1.0, .4, .1, (x, 1.87, z-.01), c) for x, z in ((1.2, .9), (1.2, 2.95), (-.4, .9))]; [box(.4, 1.0, .1, (1.87, -x, z-.01), c) for x, z in ((1.2, .9), (1.2, 2.95), (-.4, .9))]
    extr([(1.78, 1.78), (-.3, 1.78), (.1, 1.3), (.0, .8), (.6, .5), (.5, .0), (1.0, -.3), (1.78, -.9)][::-1], .18, (0, 0, 2.75), c, 'xy', b=0); [rod((x, y, 2.83), (x-.35*q, y-.3*(1-q), 2.7), .012, 'rust') for x, y, q in ((.1, 1.4, 1), (.05, .9, 1), (.6, .45, .5), (.55, .1, 1), (1.0, -.25, .3), (1.4, -.6, 0))]
    for i in range(34):
        q = rand(0, 1); rock(rand(.2, .7)*(1.2-q), rand(.2, .6)*(1.2-q), rand(.15, .4)*(1.2-q), (1.5-2.9*q+rand(-.3, .3), 1.4-2.7*rand(0, 1)*q-rand(0, .3), .1), pick('concrete#a8a49a', 'brick#8a5a4a', 'concrete#8a8880'), sub=1)
    beam((-1.2, -.6, .2), (1.2, 1.0, 1.5), .16, .16, 'driftwood'); [tuft(9, .35, .02, .1, at_=(x, y, .1)) for x, y in ((-1.8, 1.6), (-1.7, -1.5), (1.5, -1.8), (-.6, -1.7))]


@asset('scifi', 'radiation-barrels-leaking', PA+' survival-horror', 'toxic waste hazard')
def _():
    def drum(p, r, c='paint#d8a820'):
        with at(*p, r):
            lathe([(0, .02), (.27, .02), (.285, 0), (.285, .28), (.295, .29), (.285, .3), (.285, .57), (.295, .58), (.285, .59), (.285, .86), (.27, .84), (0, .84)], m=c, seg=36); cyl(.04, .02, (.15, 0, .84), 'steel', seg=14)
            with at(0, -.288, .435):
                cyl(.11, .008, m='black', axis='y', c=True, seg=28); cyl(.02, .012, (0, -.001, 0), 'gloss#f0c820', axis='y', c=True, seg=14); [extr([(.03*math.cos(t), .03*math.sin(t)) for t in np.linspace(a+.52, a-.52, 5)]+[(.095*math.cos(t), .095*math.sin(t)) for t in np.linspace(a-.52, a+.52, 7)], .012, (0, -.001, 0), 'gloss#f0c820', b=0) for a in (1.57, 3.665, 5.76)]
    drum((-.32, .1, 0), (0, 0, -8)); drum((.32, .18, 0), (0, 0, 14)); drum((.05, -.45, .285), (0, 90, -28), 'paint#c89018')
    G = 'glow#8aff2a*.9'
    o = spline([(.42, -.95), (.75, -.85), (.85, -.5), (.65, -.35), (.55, -.6), (.35, -.55), (.05, -.8), (.15, -1.05)], 5, True); extr(np.array(o), .012, (0, 0, .006), G, 'xy', b=.004); [ball(rand(.02, .05), (rand(.35, .7), rand(-.9, -.6), .015), G, s=(1, 1, .7), seg=12, rows=7) for _ in range(7)]
    tube([(-.32, -.19, .86), (-.33, -.2, .7), (-.31, -.205, .55), (-.32, -.2, .3)], [.025, .018, .022, .01], G, 7, flat=.6)


@asset('tools', 'water-purifier-makeshift', PA, 'post apocalypse filter still')
def _():
    planks(1.3, .6, .04, 4, (0, 0, .7), 'driftwood'); [rod((s*.55, q*.22, 0), (s*.55, q*.22, .7), .035, 'rust') for s in sides() for q in sides()]; planks(1.1, .45, .03, 3, (0, 0, .22), 'driftwood')
    with at(-.38, 0, .74):
        lathe([(0, 0), (.15, 0), (.15, .4), (.05, .5), (.05, .55), (0, .55)], m='gem#9ac8e0', seg=28); cyl(.145, .3, (0, 0, .01), 'liquid#7a6a3a', seg=26); cyl(.055, .05, (0, 0, .53), 'plastic#2a6ab0')
    with at(.02, 0, .74):
        [rod((.12*math.cos(a), .12*math.sin(a), 0), (.09*math.cos(a), .09*math.sin(a), .5), .012, 'rust') for a in (.5, 2.6, 4.7)]; lathe([(.0, .25), (.025, .25), (.11, .4), (.11, .68), (.1, .68), (.1, .4), (0, .28)], m='gem#c8e0e8', seg=26); [cyl(.097, .07, (0, 0, .4+.075*i), m, seg=22) for i, m in enumerate(('sand', 'black', 'soil'))]
    with at(.42, 0, .74):
        lathe([(0, 0), (.12, 0), (.12, .24), (.06, .3), (.06, .34), (.05, .34), (0, .33)], m='glass', seg=26); cyl(.115, .15, (0, 0, .008), 'liquid#5ac0e8', seg=24)
    tube([(-.38, 0, 1.29), (-.36, 0, 1.55), (-.05, 0, 1.6), (.02, 0, 1.42)], .012, 'copper', 8); tube([(.02, 0, .99), (.05, -.02, .9), (.25, -.05, .92), (.38, 0, 1.15), (.42, 0, 1.06)], .012, 'rubber', 8); [cyl(.13, .3, (x, 0, .25), c, seg=22) for x, c in ((-.3, 'paint#3a6a8a'), (.05, 'rust'), (.36, 'paint#7a3a2a'))]; box(.12, .02, .14, (-.38, -.155, .85), 'paint#c8302a', b=0); text('H2O', .06, (.02, -.32, .705), 'white', t=.006)


@asset('city', 'shopping-cart-scavenger', PA+' walking-sim', 'post apocalypse trolley junk')
def _():
    s_ = 'steel'
    c = lambda t, z: ((.2+.05*z)*1, -.45+.12*(1-z)*0-.03*z, 0)
    W0, W1, y0, y1 = .2, .27, -.4, .4
    for i in range(9):
        t = i/8; y = y0+(y1-y0)*t
        for s in sides():
            rod((s*W0, y, .45), (s*W1, y*1.1, .9), .005, s_, seg=5)
    for z in np.linspace(0, 1, 6):
        w = W0+(W1-W0)*z; [rod((s*w, y0*(1+.1*z), .45+.45*z), (s*w, y1*(1+.1*z), .45+.45*z), .005, s_, seg=5) for s in sides()]; [rod((-w, y*(1+.1*z), .45+.45*z), (w, y*(1+.1*z), .45+.45*z), .005, s_, seg=5) for y in (y0, y1)]
    [rod((-W0+i*.057, y0, .45), (-W0+i*.057, y1, .45), .005, s_, seg=5) for i in range(8)]; [rod((x, y0, .45), (x*1.35, y0*1.1, .9), .005, s_, seg=5) for x in np.linspace(-.16, .16, 6)]
    for s in sides():
        tube([(s*.2, -.4, .14), (s*.2, .35, .16), (s*.22, .42, .45), (s*.27, .5, .98)], .014, s_, 8, 3); rod((s*.2, -.38, .14), (s*.2, -.38, .45), .012, s_); [(torus(.045, .018, (s*.2, y, .065), 'rubber', axis='x', seg=18, seg2=7), rod((s*.2, y, .065), (s*.2, y, .15), .012, s_)) for y in (-.38, .33)]
    rod((-.27, .5, .98), (.27, .5, .98), .018, 'plastic#c8302a'); box(.36, .5, .28, (0, .05, .48), 'cloth#5a6a4a', (0, 0, 5), b=.08); cyl(.1, .42, (.02, -.15, .9), 'cloth#a85a3a', axis='x', c=True, seg=22); [torus(.101, .01, (x, -.15, .9), 'rope', axis='x', seg=20, seg2=6) for x in (-.1, .13)]; box(.24, .2, .2, (-.06, .2, .74), 'paper#b08a5a', (0, 0, -15), b=.005); rod((.16, .1, .6), (.24, .16, 1.35), .016, 'driftwood'); extr([(0, 0), (.3, -.03), (.26, .1), (.3, .2), (0, .2)], .01, (.24, .16, 1.13), 'cloth#c8a030', b=0); lathe([(0, 0), (.07, 0), (.07, .16), (.03, .2), (.03, .23), (0, .23)], (.1, .28, .76), 'gem#6aa8d0', 20); torus(.15, .055, (-.3, -.05, .62), 'tyre', axis='x', seg=24, seg2=8)


@asset('characters', 'wasteland-survivor-hooded', PA+' survival-horror', 'post apocalypse scavenger human')
def _():
    c, r, l = person(1.78, sk='#c89a78', top='#6a5a48', low='#4a4a44', shoe='#3a2c22', hair='#3a2c22', hs='short', sleeve='#7a6a54', belt='leather#4a3220', arms=(((-.22, 0, .62), (-.25, -.16, .6)), ((.22, .0, .6), (.24, -.1, .5))))
    z = c[2]
    sheet(lambda u, v: ((.135+.02*math.sin(v*3))*math.sin((u-.5)*4.5), .03+.14*math.cos((u-.5)*4.5)*(1 if v < .9 else .95)-.0, z+.15*math.cos(v*1.9)-.09*v), 24, 9, 'cloth#6a5a40', .012); ball(.128, (0, .035, z+.055), 'cloth#6a5a40', s=(1.02, 1, .92), seg=24, rows=14)
    lathe([(.09, .04), (.14, .0), (.2, -.07), (.24, -.13), (.22, -.13), (.13, -.02), (.08, .02)], (0, 0, 1.5), 'cloth#8a4a30', 28, flute=(9, .05)); box(.13, .05, .08, (0, c[1]-.1, z-.095), 'rubber#3a3e38', b=.02); [cyl(.03, .03, (s*.05, c[1]-.125, z-.06), 'gunmetal', rot=(90, 0, s*30), c=True, seg=16) for s in sides()]; box(.17, .03, .05, (0, c[1]-.1, z+.0), 'gem#c8902a', b=.012)
    box(.34, .2, .42, (0, .22, 1.02), 'cloth#5a5a40', b=.05); cyl(.08, .42, (0, .22, 1.5), 'cloth#7a3a28', axis='x', c=True, seg=20); tube([(-.15, -.12, 1.42), (0, -.17, 1.2), (.17, -.13, 1.0)], .016, 'leather#4a3220', 8, flat=2); [box(.07, .035, .08, (x, -.15, .92), 'leather#6a4a30', b=.01) for x in (-.12, .12)]; [box(.1, .03, .13, (s*.1, -.07, .45), 'rust', b=.01) for s in sides()]
    x, y, zz = r
    rod((x, y+.05, zz-.0), (x+.0, y-.75, zz+.35), .018, 'steel'); [torus(.02, .006, (x, y-.05-.03*i, zz+.045+.0135*i), 'rope', axis='y', seg=14, seg2=5) for i in range(5)]; [rod((x, y-.62, zz+.29), (x+q*.09, y-.68, zz+.32), .007, 'rust', .001) for q in sides()]; extr(gear(10, .09, .02), .02, (x, y-.75, zz+.35), 'rust', 'yz', b=0)


@asset('city', 'gas-pump-abandoned', PA+' driving-and-truck-sim', 'petrol station rusty retro')
def _():
    r = 'paint#b04a34'
    box(1.1, .8, .14, m='concrete', b=.02); box(.6, .42, 1.35, (0, 0, .14), r, b=.05); box(.62, .44, .06, (0, 0, .5), 'chrome', b=.01); box(.64, .46, .08, (0, 0, .14), 'rust'); cyl(.3, .16, (0, 0, 1.78), 'gloss#f0e8d0', axis='y', c=True, seg=38); torus(.3, .02, (0, -.08, 1.78), 'chrome', axis='y', seg=38, seg2=7); text('GAS', .16, (0, -.087, 1.71), 'gloss#c8302a', t=.012); cyl(.08, .06, (0, 0, 1.47), 'chrome')
    box(.44, .02, .34, (0, -.215, 1.02), 'black', b=.004); [box(.38, .012, .08, (0, -.226, 1.23-.1*i), 'gloss#f4eed8', b=0) for i in range(3)]; [text(t, .055, (0, -.234, 1.242-.1*i), 'black', t=.004) for i, t in enumerate(('0013', '0472', '199'))]; box(.42, .02, .2, (0, -.215, .66), 'rust', (0, 0, 0), b=.01)
    tube([(.3, -.05, 1.25), (.48, -.1, 1.2), (.52, -.12, .6), (.42, -.12, .3), (.36, -.1, .55), (.36, -.08, .88)], .018, 'rubber', 9, 5); box(.05, .1, .14, (.35, -.08, .86), 'chrome', b=.01); rod((.35, -.08, .97), (.35, -.2, 1.05), .012, 'chrome'); [tuft(9, .28, .018, .08, at_=(x, y, 0)) for x, y in ((-.55, -.4), (.55, .35), (-.4, .43), (.2, -.45))]; [cyl(.05, .5, (s*.7, -.2, 0), 'paint#d8b030') for s in sides()]


# ---- household and shop
HS = 'life-sim job-simulator tycoon'


@asset('home', 'ironing-board-shirt', HS, 'laundry iron clothes')
def _():
    o = np.array(spline([(.62, .16), (-.35, .17), (-.6, .09), (-.68, 0), (-.6, -.09), (-.35, -.17), (.62, -.16)], 5, True)); extr(o, .03, (0, 0, .86), 'cloth#6a9ac0', 'xy', b=.012); extr(inset(o, .02), .015, (0, 0, .838), 'steel', 'xy', b=0)
    [[rod((q*.42, s*.05*q, .84), (-q*.45, s*.05*q+.0, .03), .012, 'white') for s in (1,)] for q in sides()]; [rod((q*.45, -.18, .03), (q*.45, .18, .03), .014, 'white') for q in sides()]; [cyl(.018, .03, (q*.45, s*.18, .03), 'black', axis='y', c=True) for q in sides() for s in sides()]
    sheet(lambda u, v: (-.3+.5*v, (u-.5)*.62, .897+.0*u-(0 if abs(u-.5) < .27 else ((abs(u-.5)-.27)*1.9)**1.0*.55)+.003*math.sin(v*30)), 22, 12, 'cloth#f4f4f8', .006); [extr([(0, 0), (.06, .05), (.0, .1)], .008, (.2, s*.0, .902), 'cloth#e8e8f0', 'xy', b=0, rot=(0, 0, 90*s-90)) for s in sides()]; [ball(.005, (-.25+i*.08, 0, .904), 'gloss#c8ccd4', s=(1, 1, .4), seg=8, rows=5) for i in range(5)]
    with at(.45, 0, .895, (0, 0, 80)):
        S_ = np.array(spline([(0, -.13), (.05, -.04), (.055, .1), (-.055, .1), (-.05, -.04)], 4, True)); extr(S_, .012, (0, 0, .006), 'chrome', 'xy', b=.002); loft([[(p[0]*k, p[1]*k+.01*(1-k), z) for p in S_] for z, k in ((.012, .97), (.045, .85), (.065, .55))], 'plastic#d8506a'); tube([(0, -.06, .06), (0, -.05, .1), (0, .02, .115), (0, .08, .1), (0, .085, .055)], .013, 'plastic#f4f0f0', 10, 4); tube([(0, .09, .09), (.05, .16, .12), (.12, .2, .02), (.2, .12, .01)], .004, 'black', 6)


@asset('home', 'mop-bucket-wringer', HS, 'cleaning janitor wet floor')
def _():
    y = 'plastic#e8b820'
    loft([[(x*w, q*d, z) for x, q in rrect(2, 2, .35, 4)] for z, w, d in ((.09, .15, .2), (.1, .16, .21), (.38, .2, .27), (.4, .21, .28), (.4, .19, .26), (.12, .15, .2))], y); box(.36, .48, .01, (0, 0, .3), 'liquid#7ab8c8', b=0); [(torus(.03, .014, (s*.13, q*.18, .044), 'rubber', axis='x', seg=16, seg2=7), rod((s*.13, q*.18, .05), (s*.13, q*.18, .1), .01, 'steel')) for s in sides() for q in sides()]
    box(.3, .16, .2, (0, .17, .38), 'plastic#d0a010', b=.02); [box(.26, .012, .012, (0, .08, .41+i*.03), 'black', b=0) for i in range(5)]; tube([(.17, .17, .5), (.2, .17, .75), (.2, .1, .85)], .014, 'steel', 8); cyl(.02, .1, (.2, .08, .87), 'rubber', rot=(50, 0, 0))
    rod((-.05, -.1, .38), (-.2, .2, 1.55), .014, 'wood#c8a060'); box(.14, .04, .05, (-.04, -.11, .37), 'plastic#2a6ab0', (14, -7, 0), b=.01); [tube([(-.09+i*.012, -.11+.02*(i % 3-1), .37), (-.1+i*.015, -.12+.05*(i % 3-1), .33), (-.11+i*.017, -.12+.06*(i % 3-1), .27)], .011, 'cloth#e8e4d8', 5, 2) for i in range(11)]
    for s in sides():
        beam((.52, s*.13, 0), (.52, s*.02, .6), .28, .015, y, (0, 1, 0))
    with at(.52, -.085, .28, (10.4, 0, 0)):
        extr([(-.1, 0), (.1, 0), (0, .17)], .012, (0, -.012, 0), 'black', b=0); box(.012, .01, .07, (0, -.022, .05), y, b=0); box(.012, .01, .012, (0, -.022, .025), y, b=0)


@asset('home', 'broom-dustpan-set', HS, 'cleaning sweep')
def _():
    with at(-.12, 0, 0, (-6, 4, 0)):
        rod((0, 0, .16), (0, 0, 1.35), .012, 'wood#c89a5a'); ball(.014, (0, 0, 1.35), 'plastic#c8302a', seg=10, rows=7); hull([(s*a, q*b, z) for s in sides() for q in sides() for a, b, z in ((.03, .02, .22), (.14, .028, .15), (.14, .028, .13))], 'plastic#c8302a', .006); [rod((x, y, .135), (x*1.2, y*1.35, .005), .0055, 'straw', .0035, 5) for x in np.linspace(-.13, .13, 24) for y in (-.018, 0, .018)]
    with at(.2, -.05, 0, (0, 0, -15)):
        c = 'plastic#2a7ab0'
        hull([(s*a, y, z) for s in sides() for a, y, z in ((.13, -.15, 0), (.13, -.15, .004), (.11, .1, .02), (.11, .1, .026))], c); [hull([(s*a, y, z) for a, y, z in ((.13, -.15, 0), (.124, -.15, .006), (.11, .1, .02), (.104, .1, .02), (.11, .1, .08), (.104, .1, .08))], c) for s in sides()]; box(.22, .008, .07, (0, .1, .015), c, b=.003); tube([(0, .1, .06), (0, .18, .09), (0, .28, .1)], .014, c, 10); [torus(.012, .003, (0, .27, .099), 'black', axis='y', seg=12, seg2=5)]; [ball(rand(.004, .012), (rand(-.09, .09), rand(-.1, .06), .02), pick('soil', 'paper#e8e0d0', 'leaf#a87a3a'), s=(1, 1, .5), seg=7, rows=4) for _ in range(16)]


@asset('home', 'clothes-rack-garments', HS, 'shop boutique fashion wardrobe')
def _():
    [rod((s*.75, 0, .08), (s*.75, 0, 1.6), .018, 'chrome') for s in sides()]; rod((-.8, 0, 1.6), (.8, 0, 1.6), .018, 'chrome'); rod((-.75, 0, .2), (.75, 0, .2), .014, 'chrome'); [(rod((s*.75, -.25, .08), (s*.75, .25, .08), .018, 'chrome'), [ball(.035, (s*.75, q*.24, .035), 'black', seg=12, rows=8) for q in sides()]) for s in sides()]
    C = ('#c8405a', '#2a4a7a', '#e8c040', '#4a8a6a', '#e8e4dc', '#7a4a8a', '#d87030')
    for i in range(7):
        x = -.6+i*.19; c = C[i]; L = (.75, .95, .6, 1.05, .7, .85, .65)[i]
        with at(x, 0, 0, (0, 0, rand(-7, 7))):
            tube([(0, 0, 1.52), (0, .01, 1.56), (0, .02, 1.62), (0, -.0, 1.635), (0, -.02, 1.615)], .004, 'chrome', 6); tube([(0, -.2, 1.44), (0, -.08, 1.5), (0, 0, 1.53), (0, .08, 1.5), (0, .2, 1.44)], .009, 'pine', 7)
            loft([[(a*t, b*w+.0, z) for a, b in rrect(2, 2, .8, 4)] for z, w, t in ((1.52, .05, .02), (1.48, .13, .032), (1.43, .205, .036), (1.2, .18, .04), (1.44-L*.6, .19, .045), (1.44-L, .24, .055))], 'cloth'+c, sm=1); [tube([(0, s*.19, 1.42), (0, s*.25, 1.25), (.0, s*.26, .98)], [.035, .04, .034], 'cloth'+c, 9, 3, flat=1.6) for s in sides() if i % 3 != 1]


@asset('home', 'cash-register-antique', HS, 'shop till brass money vintage')
def _():
    b, w = 'brass', 'walnut'
    box(.46, .42, .12, m=w, b=.012)
    with node('drawer', 0, -.1, .02):
        box(.42, .3, .085, (0, 0, 0), w, b=.004); cyl(.012, .06, (0, -.155, .04), b, axis='x', c=True); [box(.075, .18, .006, (-.16+i*.08, -.03, .083), 'black', b=0) for i in range(5)]; [cyl(.013, .006, (-.16+i*.08+rand(-.012, .012), -.03+rand(-.05, .05), .088), pick('gold', 'copper', 'steel'), seg=14) for i in range(5) for _ in range(2)]
    hull([(s*.2, y, z) for s in sides() for y, z in ((-.16, .12), (.18, .12), (-.14, .2), (0, .38), (.05, .42), (.18, .42))], b, .01); hull([(s*.13, y, z) for s in sides() for y, z in ((.04, .41), (.16, .41), (.05, .53), (.15, .53))], b, .012); box(.2, .01, .06, (0, .036, .45), 'black', b=0); [text(t, .035, (-.06+i*.06, .03, .462), 'white', t=.003) for i, t in enumerate('425')]
    for j in range(4):
        for i in range(6):
            p = np.array((-.14+i*.056, -.14+j*.036, .2+j*.0465)); d = np.array((0, -.045, .035)); rod(tuple(p), tuple(p+d), .004, 'steel'); cyl(.015, .008, tuple(p+d), 'gloss#f4ecd8' if (i+j) % 4 else 'gloss#c8302a', rot=(52, 0, 0), c=True, seg=16)
    rod((.2, .05, .25), (.26, .05, .25), .012, 'steel'); rod((.26, .05, .25), (.26, -.08, .33), .008, 'steel'); cyl(.014, .05, (.275, -.08, .33), w, axis='x', c=True); [tube([(s*.17, -.165, .15), (s*.1, -.168, .19), (0, -.166, .155), (-s*.02, -.167, .175)], .005, 'gold', 6) for s in sides()]


@asset('home', 'supermarket-shelf-stocked', HS, 'grocery store aisle products')
def _():
    w = 'metal#e4e6e4'
    box(1.5, .05, 1.8, (0, .22, 0), w); [box(.04, .48, 1.8, (s*.75, 0, 0), w) for s in sides()]; Z = (.1, .52, .94, 1.36)
    [(box(1.46, .44, .03, (0, 0, z), w), box(1.46, .012, .05, (0, -.23, z-.01), 'plastic#d8302a'), [box(.07, .004, .03, (-.55+i*.27, -.238, z), 'white', b=0) for i in range(5)]) for z in Z]; box(1.54, .5, .16, (0, 0, 1.8), 'plastic#d8302a', b=.02); text('SALE', .1, (0, -.255, 1.83), 'white', t=.01)
    for i in range(9):
        for k in range(2):
            x, z = -.66+i*.165, Z[0]+.03+k*.155
            c = ('#e8a020', '#3a8a4a', '#c8302a')[i//3]; cyl(.062, .15, (x, -.1, z), 'chrome', seg=20); cyl(.0635, .11, (x, -.1, z+.02), 'paper'+c, seg=20); box(.05, .002, .04, (x, -.164, z+.05), 'white', b=0)
    for i in range(8):
        c = ('#e8c030', '#d8502a', '#3a6ab0', '#8a4a9a')[i//2]; box(.15, .1, .3+.02*(i % 2), (-.62+i*.178, -.1, Z[1]+.03), 'paper'+c, (0, 0, rand(-3, 3)), b=.004); extr(circ(.045, 16), .003, (-.62+i*.178, -.155, Z[1]+.2), 'white', b=0)
    for i in range(12):
        c = ('#d8302a', '#5a9a3a', '#e8902a')[i//4]; lathe([(0, 0), (.042, 0), (.045, .15), (.02, .23), (.02, .27), (0, .27)], (-.65+i*.118, -.1, Z[2]+.03), 'gem'+c, 14); cyl(.022, .025, (-.65+i*.118, -.1, Z[2]+.295), 'white', seg=12)
    for i in range(6):
        c = ('#f0d8a0', '#e8a0b0', '#a0d0e8')[i//2]; blob(.1, (-.6+i*.24, -.08, Z[3]+.13), 'plastic'+c, (1, .75, 1.15), n=.12, sub=2); box(.09, .005, .07, (-.6+i*.24, -.163, Z[3]+.09), 'white', b=0)


@asset('home', 'mannequin-evening-dress', HS+' visual-novel', 'fashion shop tailor gown')
def _():
    lathe([(0, 0), (.2, 0), (.19, .025), (.03, .05), (0, .05)], m='walnut', seg=32); cyl(.016, .9, (0, 0, .04), 'brass')
    V = sdf([((0, 0, 1.02), None, (.17, .115, .13), 0, '#ffffff'), ((0, 0, 1.16), (0, 0, 1.3), .1, .125, '#ffffff'), ((0, .01, 1.42), None, (.17, .09, .06), 0, '#ffffff'), ((-.07, -.08, 1.31), None, (.06, .05, .06), 0, '#ffffff'), ((.07, -.08, 1.31), None, (.06, .05, .06), 0, '#ffffff'), ((0, .015, 1.45), (0, .01, 1.58), .055, .05, '#ffffff')], .025, 56, 'cloth#e8dcc4'); lathe([(0, .05), (.02, .045), (.012, .02), (.05, 0), (0, 0)], (0, .01, 1.62), 'walnut', 22)
    c = 'cloth#7a1a3a'
    sheet(lambda u, v: ((lambda a, r, k: (r*1.02*math.sin(a)*(1+k*math.cos(a*11)), .005-r*.78*math.cos(a)*(1+k*math.cos(a*11)), 1.18-1.1*v))((u-.5)*TAU*.9999, float(np.interp(v, [0, .13, .3, .7, 1], [.122, .195, .21, .27, .39])), .07*v)), 90, 14, c, .008)
    sheet(lambda u, v: ((lambda a, r: (r*1.0*math.sin(a), -.0-r*.88*math.cos(a), 1.17+.2*v+.035*v*math.cos(a*2-math.pi)))((u-.5)*TAU*.9999, float(np.interp(v, [0, .4, 1], [.126, .175, .176])))), 48, 8, c, .008); torus(.128, .012, (0, 0, 1.175), 'gold', seg=36, seg2=6, rot=(0, 0, 0)); [tube([(s*.09, -.12, 1.38), (s*.105, -.05, 1.48), (s*.1, .07, 1.46), (s*.09, .115, 1.36)], .007, c, 7, flat=2) for s in sides()]; [ball(.0085, (.066*math.sin(a), -.066*math.cos(a)+.012, 1.5-.018*math.cos(a)), 'gloss#f8f4ec', seg=8, rows=6) for a in np.arange(20)*TAU/20]
    cyl(.03, .016, (.09, -.115, 1.18), 'gem#e04a7a', axis='y', c=True, seg=16)


@asset('home', 'sewing-machine-vintage', HS, 'tailor fabric thread antique')
def _():
    k, g = 'gloss#16181c', 'gold'
    box(.46, .24, .05, m='walnut', b=.012); box(.4, .18, .025, (0, 0, .05), k, b=.008); tube([(.13, 0, .07), (.13, 0, .2), (.12, 0, .28), (.02, 0, .3), (-.1, 0, .29), (-.15, 0, .27)], [.04, .035, .038, .032, .03, .033], k, 18, 5, flat=.85); box(.055, .06, .12, (-.15, 0, .19), k, b=.012); rod((-.15, -.012, .19), (-.15, -.012, .08), .003, 'chrome'); rod((-.15, .008, .19), (-.15, .008, .09), .005, 'chrome'); box(.03, .035, .006, (-.15, -.005, .083), 'chrome', b=.002); box(.09, .09, .004, (-.15, 0, .0745), 'chrome', b=0)
    with node('handwheel', .185, 0, .25):
        torus(.06, .012, m='chrome', axis='x', seg=34, seg2=8); [rod((0, 0, 0), (0, .06*math.cos(a), .06*math.sin(a)), .006, 'chrome') for a in np.arange(5)*TAU/5]; cyl(.018, .05, m=g, axis='x', c=True); cyl(.009, .04, (.03, .045, .03), 'walnut', axis='x', c=True)
    cyl(.004, .08, (.02, 0, .33), 'chrome'); cyl(.017, .05, (.02, 0, .335), 'cloth#c8302a', seg=20); [cyl(.02, .005, (.02, 0, z), 'pine', seg=20) for z in (.332, .384)]; tube([(.02, -.018, .37), (-.08, -.02, .335), (-.15, -.035, .28), (-.15, -.014, .1)], .0012, 'cloth#c8302a', 4, 0)
    [tube([(x, -.0335 if x < .06 else -.04, z) for x, z in q], .0025, g, 6) for q in ([(.08, .3), (.03, .285), (-.02, .305), (-.07, .285)], [(.13, .12), (.145, .16), (.115, .2), (.135, .24)])]; sheet(lambda u, v: (-.32+.3*u, -.16+.3*v, .083-.03*max(0, .45-u)*3+.004*math.sin(v*20+u*9)), 18, 16, 'cloth#5a8ab0', .004); [cyl(.012, .022, (.12+.035*i, -.085, .075), 'cloth'+c, seg=14) for i, c in enumerate(('#e8c040', '#4a9a5a'))]


@asset('city', 'recycling-bins-row', HS+' city-builder', 'waste sorting eco street')
def _():
    for i, (c, k) in enumerate((('#2a6ab0', 'paper#f0ece0'), ('#e0b020', 'plastic#e85a4a'), ('#3a8a4a', 'gem#5ab07a'))):
        with at(-.75+i*.75, 0, 0):
            m = 'plastic'+c
            hull([(s*a, q*b+.0, z) for s in sides() for q in sides() for a, b, z in ((.22, .24, .08), (.28, .32, .95))], m, .03); box(.6, .7, .05, (0, 0, .95), m, b=.015); box(.58, .08, .06, (0, .35, .93), m, b=.02); [(torus(.08, .03, (s*.24, .28, .11), 'rubber', axis='x', seg=22, seg2=8), cyl(.05, .04, (s*.24, .28, .11), m, axis='x', c=True)) for s in sides()]; [box(.03, .02, .6, (s*.13, -.3+.0, .25), m, (-6, 0, 0), b=.005) for s in sides()]
            with node('lid_%d' % i, 0, .33, 1.0, ((-58, 0, 0) if i == 1 else (0, 0, 0))):
                hull([(s*a, y, z) for s in sides() for a, y, z in ((.3, 0, 0), (.3, -.69, 0), (.27, -.05, .07), (.27, -.62, .05))], m, .01)
            with at(0, -.275, .6, (-6.5, 0, 0)):
                for q in range(3):
                    with at(0, -.018, 0, (0, q*120, 0)):
                        extr([(-.045, .06), (.03, .06), (.03, .045), (.065, .072), (.03, .1), (.03, .085), (-.045, .085)], .008, m='white', b=0)
            if i == 1:
                [blob(.09, (rand(-.15, .15), rand(-.18, .18), 1.0), pick('plastic#e85a4a', 'plastic#5ab0d8', 'plastic#f0f0ec'), n=.4, sub=2) for _ in range(8)]
    [box(.2, .28, .02, (-.72+.02*k, -.62, .02*k), 'paper#c8a070', (0, 0, 8*k), b=0) for k in range(4)]; lathe([(0, 0), (.04, 0), (.04, .16), (.016, .22), (.016, .28), (0, .28)], (.95, -.55, .04), 'gem#5ab07a', 16, (90, 0, 30))


@asset('home', 'barber-chair-red', HS, 'salon haircut retro')
def _():
    r, k = 'leather#b02a2a', 'chrome'
    lathe([(0, 0), (.32, 0), (.32, .03), (.12, .07), (.09, .1), (.08, .4), (0, .4)], m=k, seg=40); cyl(.12, .04, (0, 0, .38), k); box(.58, .56, .06, (0, 0, .42), k, b=.02); box(.5, .52, .13, (0, -.02, .48), r, b=.05); box(.5, .13, .62, (0, .27, .55), r, (-12, 0, 0), b=.05); [box(.48, .02, .012, (0, .19-.0*i+.027*i, .7+i*.13), 'leather#8a1e1e', (-12, 0, 0), b=.004) for i in range(4)]; [rod((s*.06, .4, 1.12), (s*.06, .42, 1.28), .012, k) for s in sides()]; box(.28, .11, .16, (0, .41, 1.24), r, (-12, 0, 0), b=.05)
    for s in sides():
        tube([(s*.3, -.2, .48), (s*.32, -.24, .72), (s*.32, .15, .74), (s*.3, .22, .5)], .022, k, 10, 3); box(.09, .4, .05, (s*.32, -.04, .75), r, b=.022); beam((s*.2, -.28, .42), (s*.2, -.52, .16), .03, .03, k)
    box(.48, .16, .03, (0, -.56, .14), k, (18, 0, 0), b=.008); [box(.42, .01, .008, (0, -.6+i*.03, .162+.01*i), 'black', (18, 0, 0), b=0) for i in range(4)]; rod((.12, .1, .3), (.42, .2, .42), .014, k); ball(.024, (.43, .205, .425), 'black', seg=12, rows=8)


# ---- pickups
PU = '3d-platformer endless-runner party-minigames'


@asset('play', 'magnet-horseshoe-pickup', PU+' idle-and-incremental', 'power up attract coins')
def _():
    lathe([(0, 0), (.22, 0), (.2, .03), (0, .04)], m='gloss#3a4a8a', seg=30)
    with node('magnet', 0, 0, .42):
        P = [(math.cos(t)*.17, math.sin(t)*.17-.02) for t in np.linspace(math.pi, TAU, 21)]; Q = [(math.cos(t)*.085, math.sin(t)*.085-.02) for t in np.linspace(TAU, math.pi, 17)]
        extr([(-.17, .13)]+P+[(.17, .13), (.085, .13)]+Q+[(-.085, .13)], .1, m='gloss#d8242a', b=.012); [box(.085, .1, .08, (s*.1275, 0, .13), 'chrome', b=.01) for s in sides()]
        [tube([(s*.1275+.03*k, 0, .24+.03*abs(k)), (s*.1275+.055*k, 0, .29+.03*abs(k)), (s*.1275+.035*k, 0, .33+.03*abs(k)), (s*.1275+.06*k, 0, .38+.03*abs(k))], .007, 'glow#5ad0ff*1.9', 6, 0) for s in sides() for k in (-1, 0, 1)]


@asset('play', 'bomb-round-fuse', PU+' action-roguelite', 'explosive cartoon weapon')
def _():
    ball(.2, (0, 0, .2), 'gloss#1c1e28', seg=44, rows=28); cyl(.065, .06, (0, 0, .38), 'gunmetal', seg=26, r2=.06); rope([(0, 0, .43), (.01, 0, .5), (.05, .01, .55), (.1, .0, .54), (.13, -.01, .58)], .012); flame(.12, .028, (.13, -.01, .575)); [rod((.13, -.01, .6), (.13+.09*math.cos(a), -.01+.05*math.sin(a*2), .6+.09*math.sin(a)), .005, 'glow#ffd040*2', .001, 5) for a in np.arange(9)*TAU/9]; [ball(.03, (s*.065, -.183, .245), 'white', s=(1, .4, 1.3), seg=16, rows=10) for s in sides()]; [ball(.014, (s*.06, -.196, .24), 'black', s=(1, .4, 1.3), seg=12, rows=8) for s in sides()]; [box(.07, .02, .018, (s*.068, -.185, .29), 'black', (0, s*22, 0), c=True, b=.005) for s in sides()]


@asset('play', 'shield-bubble-pickup', PU+' twin-stick-shooter', 'power up protection sphere')
def _():
    lathe([(0, 0), (.24, 0), (.22, .03), (.12, .06), (0, .06)], m='gunmetal', seg=34); torus(.17, .012, (0, 0, .05), 'glow#3ac8ff*2', seg=34, seg2=6)
    with node('shield', 0, 0, .45):
        o = np.array(spline([(0, .16), (.07, .14), (.13, .145), (.13, .02), (.08, -.1), (0, -.17), (-.08, -.1), (-.13, .02), (-.13, .145), (-.07, .14)], 3, True)); extr(o, .04, m='chrome', b=.012); extr(inset(o, .02), .052, m='gloss#2a7ad8', b=.006); extr([(-.022, -.08), (.022, -.08), (.022, -.0), (.075, 0), (.075, .044), (.022, .044), (.022, .1), (-.022, .1), (-.022, .044), (-.075, .044), (-.075, 0), (-.022, 0)], .064, m='gloss#f4f8ff', b=.003)
        ball(.29, m='glass', seg=40, rows=26); [torus(.292, .0035, rot=r, m='glow#5ad8ff*1.6', seg=46, seg2=5) for r in ((20, 0, 0), (80, 30, 0), (100, -35, 0))]


@asset('play', 'clock-bonus-time', PU+' match-3', 'power up alarm timer')
def _():
    r = 'gloss#e8452a'
    with at(0, 0, .3):
        cyl(.2, .12, m=r, axis='y', c=True, seg=46, b=.02); cyl(.165, .125, m='gloss#fbf8ee', axis='y', c=True, seg=44); [box(.012 if i % 3 else .02, .006, .025 if i % 3 else .035, (.138*math.sin(i*TAU/12), -.064, .138*math.cos(i*TAU/12)), 'black', (0, i*30, 0), c=True, b=0) for i in range(12)]
        with node('hands', 0, -.07, 0):
            box(.018, .008, .11, (.0, 0, .045), 'black', c=True, b=.002); box(.02, .008, .08, (.03, 0, .0), 'black', (0, 90, 0), c=True, b=.002) ; cyl(.016, .016, m=r, axis='y', c=True)
        for s in sides():
            with at(s*.13, 0, .19, (0, s*36, 0)):
                lathe([(0, .055), (.03, .052), (.065, .02), (.07, 0), (0, 0)], m='gold', seg=26); ball(.012, (0, 0, .058), 'gold', seg=10, rows=7)
            rod((s*.12, 0, -.16), (s*.17, 0, -.285), .02, 'gold', .014); ball(.02, (s*.17, 0, -.28), 'gold', seg=12, rows=8)
        rod((0, 0, .2), (0, 0, .27), .008, 'gold'); cyl(.022, .04, (0, 0, .27), 'gold', axis='x', c=True); tube([(-.06, 0, .27), (-.05, 0, .33), (0, 0, .36), (.05, 0, .33), (.06, 0, .27)], .01, 'gold', 8)
        [extr([(-.016, 0), (.016, 0), (.016, .03), (.046, .03), (.046, .06), (.016, .06), (.016, .09), (-.016, .09), (-.016, .06), (-.046, .06), (-.046, .03), (-.016, .03)], .03, (.26, 0, .12), 'glow#7aff5a*1.4', b=.003)]


@asset('play', 'map-pin-marker', PU+' open-world-adventure city-builder', 'location waypoint ui')
def _():
    r = 'gloss#e0342a'
    torus(.16, .016, (0, 0, .016), 'glow#ff7a5a*1.3', seg=36, seg2=7); torus(.25, .01, (0, 0, .012), 'glow#ff7a5a*1', seg=40, seg2=6)
    with node('pin', 0, 0, .04):
        lathe([(0, 0), (.012, .015), (.06, .16), (.13, .29), (.165, .4), (.16, .48), (.11, .56), (.05, .59), (0, .595)], m=r, seg=44, sm=2); [cyl(.085, .05, (0, s*.155, .41), 'gloss#fbf8f4', axis='y', c=True, seg=34, b=.01) for s in sides()]


@asset('play', 'arrow-pointer-3d', PU, 'direction waypoint guide ui')
def _():
    lathe([(0, 0), (.2, 0), (.18, .03), (0, .035)], m='gloss#2a3a5a', seg=32); torus(.17, .01, (0, 0, .034), 'glow#5affb0*1.7', seg=32, seg2=6)
    with node('arrow', 0, 0, .5):
        extr([(0, -.3), (.22, -.04), (.09, -.04), (.09, .26), (-.09, .26), (-.09, -.04), (-.22, -.04)], .12, m='gloss#2ac870', b=.02); extr([(0, -.24), (.16, -.065), (.06, -.065), (.06, .23), (-.06, .23), (-.06, -.065), (-.16, -.065)], .132, m='gloss#8af0b0', b=.004)


@asset('scifi', 'battery-energy-pickup', PU+' arena-fps', 'power up charge cell')
def _():
    with node('battery', 0, 0, .05):
        cyl(.1, .36, m='gloss#22262e', seg=36, b=.012); [cyl(.106, .05, (0, 0, z), 'chrome', seg=36, b=.008) for z in (-.003, .315)]; cyl(.045, .04, (0, 0, .36), 'chrome', seg=24); [cyl(.103, .045, (0, 0, .07+i*.06), 'glow'+c+'*1.5', seg=36) for i, c in enumerate(('#ff5a3a', '#ffc83a', '#a0f03a', '#3af08a'))]; [box(.03, .015, .26, (.103*math.cos(a), .103*math.sin(a), .05), 'gunmetal', (0, 0, math.degrees(a)+90), b=.004) for a in np.arange(4)*TAU/4]
        extr([(.012, .11), (-.05, -.01), (-.008, -.01), (-.02, -.11), (.05, .02), (.006, .02)], .02, (0, -.116, .18), 'gloss#fbf4d0', b=.003)
    lathe([(0, 0), (.16, 0), (.15, .03), (.12, .04), (0, .04)], m='gunmetal', seg=32); torus(.135, .008, (0, 0, .036), 'glow#3af08a*1.8', seg=32, seg2=6)


@asset('play', 'easter-eggs-painted', PU+' life-sim', 'spring basket holiday')
def _():
    lathe([(0, .015), (.17, .015), (.2, .06), (.23, .15), (.24, .15), (.21, .05), (.18, 0), (0, 0)], m='straw', seg=40); [torus(.19+.0125*i, .012, (0, 0, .03+i*.03), 'straw', seg=40, seg2=6) for i in range(5)]; tube([(-.23, 0, .14), (-.21, 0, .32), (0, 0, .43), (.21, 0, .32), (.23, 0, .14)], .013, 'straw', 9, 5)
    [leaf(rand(.08, .14), .012, (.17*math.sqrt(i/60)*math.cos(i*2.4), .17*math.sqrt(i/60)*math.sin(i*2.4), .09), 'leaf#6ab04a', (0, -rand(15, 80), rand(0, 360)), t=0, droop=.4) for i in range(60)]
    def egg(p, r, c, d, k):
        with at(*p, r):
            f = lambda z: .052*math.sqrt(max(0, 1-(z/.066)**2))*(1-.16*z/.066)
            lathe([(f(z), z) for z in np.linspace(-.066, .066, 15)], m='gloss'+c, seg=28)
            if k == 0: [lathe([(f(z0-.004)-.002, z0-.0045), (f(z0-.004)+.0012, z0-.004), (f(z0+.004)+.0012, z0+.004), (f(z0+.004)-.002, z0+.0045)], m='gloss'+d, seg=28) for z0 in (-.03, 0, .03)]
            elif k == 1: [ball(.0085, (f(z)*math.cos(a+z*30), f(z)*math.sin(a+z*30), z), 'gloss'+d, seg=8, rows=5) for z in (-.036, -.012, .014, .038) for a in np.arange(8)*TAU/8]
            else: tube([((f(z)+.0005)*math.cos(t), (f(z)+.0005)*math.sin(t), z) for t in np.linspace(0, TAU, 25) for z in (.012*math.cos(t*6),)], .0035, 'gloss'+d, 6, 2); [lathe([(f(z0-.003)-.002, z0-.0035), (f(z0-.003)+.0012, z0-.003), (f(z0+.003)+.0012, z0+.003), (f(z0+.003)-.002, z0+.0035)], m='gloss'+d, seg=28) for z0 in (-.032, .032)]
    egg((-.09, -.05, .15), (20, 30, 0), '#f07aa0', '#fbf4e0', 0); egg((.05, -.09, .155), (30, -20, 0), '#5ab8e8', '#f8e060', 1); egg((.09, .05, .15), (-20, -20, 30), '#f8d050', '#e85a7a', 2); egg((-.04, .08, .155), (-30, 10, 0), '#8ad070', '#fbf4e0', 1); egg((.0, .0, .19), (10, 5, 0), '#a880e0', '#f8e060', 2); egg((.3, -.12, .054), (0, 78, 25), '#f08a4a', '#fbf4e0', 0)


@asset('play', 'wheel-of-fortune-prize', 'party-minigames idle-and-incremental one-tap-casual', 'spin lucky casino carnival')
def _():
    box(1.1, .6, .1, m='walnut', b=.02); [beam((s*.42, .1, .1), (s*.08, .1, 1.35), .09, .07, 'walnut', (0, 1, 0)) for s in sides()]
    C = ('#e0342a', '#f0a020', '#f8e040', '#4ab050', '#3a9ae0', '#8a5ad0')
    with node('wheel', 0, -.02, 1.35):
        for i in range(12):
            a, b = i*TAU/12, (i+1)*TAU/12
            extr([(0, 0)]+[(.72*math.sin(t), .72*math.cos(t)) for t in np.linspace(a, b, 5)], .06, m='gloss'+C[i % 6], b=0); q = (a+b)/2
            text(('10', '50', '5', '99', '20', 'WIN')[i % 6], .1, (.56*math.sin(q)-.05*math.sin(q), -.035, .56*math.cos(q)-.05*math.cos(q)), 'white', rot=(0, math.degrees(q), 0), t=.012); cyl(.016, .07, (.72*math.sin(a), -.05, .72*math.cos(a)), 'gold', axis='y', c=True, seg=10); ball(.018, (.76*math.sin(q), -.045, .76*math.cos(q)), 'glow#fff0b0*1.7', seg=8, rows=6)
        torus(.76, .04, m='gold', axis='y', seg=56, seg2=9); cyl(.12, .12, m='gold', axis='y', c=True, seg=28); extr(star(5, .08, .035), .14, m='gloss#e0342a', b=.004)
    extr([(-.06, .1), (.06, .1), (0, -.12)], .05, (0, -.09, 2.14), 'gloss#e0342a', b=.008); beam((0, .1, 1.3), (0, .1, 2.22), .1, .05, 'walnut', (0, 1, 0)); beam((0, .1, 2.18), (0, -.1, 2.18), .09, .05, 'walnut')


@asset('play', 'gem-pile-loot', PU+' match-3 dungeon-crawler', 'jewels treasure diamonds emerald')
def _():
    cyl(.3, .012, m='cloth#5a1a3a', seg=36, r2=.29); G = ('#e03a4a', '#3ac070', '#3a7ae8', '#f0b030', '#b04ae0', '#e8f4ff')
    def gem(p, r, s, c, n=8):
        with at(*p, r, s):
            e = np.arange(n)*TAU/n
            hull(np.vstack([np.c_[np.cos(e)*.62, np.sin(e)*.62, np.full(n, .36)], np.c_[np.cos(e+.2), np.sin(e+.2), np.full(n, .1)], np.c_[np.cos(e+.2), np.sin(e+.2), np.full(n, .02)], [[0, 0, -.8]]]), 'gem'+c)
    k = 0
    for z, q, n in ((.045, .19, 12), (.05, .09, 6), (.1, .13, 8), (.15, .06, 4), (.2, 0, 1)):
        for i in range(n):
            a = i*TAU/n+z*30; gem((q*math.cos(a), q*math.sin(a), z), (rand(-60, 60), rand(-60, 60), rand(0, 360)), rand(.04, .056), G[k % 6], 6 if k % 3 else 8); k += 1
    [cyl(.025, .005, (.25*math.cos(a), .25*math.sin(a), .014), 'gold', rot=(rand(-6, 6), rand(-6, 6), 0), seg=20) for a in np.arange(9)*TAU/9]; torus(.05, .006, (.2, -.16, .02), 'gold', rot=(12, 0, 0), seg=28, seg2=7); gem((.2, -.212, .035), (80, 0, 0), .016, '#e8f4ff')
