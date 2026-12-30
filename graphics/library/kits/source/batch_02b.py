"""Batch 2: seating and tables, sports gear, firearms, houses and four-legged animals."""
from families import *  # noqa: F401,F403

# ---- home
@asset('home', 'dining-chair-oak', HOME, 'seat furniture')
def _():
    chair()


@asset('home', 'cafe-chair-bistro', HOME+' cooking-and-time-management', 'seat furniture restaurant')
def _():
    chair(.42, .42, .46, .42, 'enamel#2e5f58', style='cross', t=.03)


@asset('home', 'carver-chair-upholstered', HOME+' visual-novel', 'seat furniture armchair')
def _():
    chair(.54, .5, .44, .6, 'mahogany', 'cloth#9a3b3a', arms=True, style='pad')


@asset('home', 'rocking-chair', HOME+' psychological-horror', 'seat furniture porch')
def _():
    with at(0, 0, .07):
        chair(.52, .48, .4, .72, 'walnut', 'cloth#c8a86a', arms=True, style='spindle')
    for s in sides():
        tube([(s*.24, y, .02+.42*y*y) for y in np.linspace(-.42, .5, 9)], .02, 'walnut', 8, 2)


@asset('home', 'bar-stool-chrome', HOME+' cooking-and-time-management', 'seat furniture diner')
def _():
    lathe([(0, 0), (.21, 0), (.21, .012), (.05, .035), (.03, .06), (.03, .66), (.05, .68), (0, .68)], m='chrome', seg=28)
    torus(.15, .011, (0, 0, .26), 'chrome', seg=28, seg2=8)
    for i in ring(3):
        rod((.02, 0, .26), (.15, 0, .26), .008, 'chrome')
    lathe([(0, 0), (.17, 0), (.185, .02), (.185, .06), (.16, .085), (0, .09)], (0, 0, .68), 'leather#a82a26', 28)
    torus(.186, .009, (0, 0, .7), 'chrome', seg=28, seg2=6)


@asset('home', 'sofa-three-seat', HOME, 'couch seat furniture lounge')
def _():
    c = 'cloth#5a7186'
    box(2.1, .86, .2, (0, 0, .12), c, b=.04)
    box(2.0, .2, .56, (0, .34, .28), c, (-8, 0, 0), b=.07)
    for s in sides():
        box(.22, .88, .5, (s*.99, 0, .12), c, b=.07)
        for y in sides():
            cyl(.025, .12, (s*.92, y*.36, 0), 'walnut', r2=.035)
        box(.42, .14, .4, (s*.64, .1, .48), 'cloth#d8a24a' if s > 0 else 'cloth#e6ddca', (-18, 0, s*8), b=.06)
    for i in range(3):
        box(.585, .66, .17, ((i-1)*.59, -.08, .3), c, b=.05)
        box(.58, .18, .4, ((i-1)*.59, .2, .45), c, (-12, 0, 0), b=.07)


@asset('home', 'coffee-table-live-edge', HOME, 'furniture lounge')
def _():
    extr(spline([(-.6, -.27), (-.2, -.31), (.2, -.26), (.62, -.29), (.64, .2), (.3, .29), (-.1, .25), (-.58, .3)], 5, True), .055, (0, 0, .37), 'walnut', 'xy', b=.01, grain='x')
    for x in sides():
        tube([(x*.44, -.24, .012), (x*.44, -.2, .37), (x*.44, .2, .37), (x*.44, .24, .012)], .012, 'blackiron', 8, 0, True)
    cup(.05, .06, .006, (.2, .02, .425), 'ceramic#5f8a8c')
    for i, c in enumerate(('#c8553d', '#e8e0cc')):
        box(.24, .17, .022, (-.25, .03, .425+i*.023), 'leather'+c, (0, 0, 8+i*14), b=.003)


@asset('home', 'dining-table-farmhouse', HOME+' cooking-and-time-management', 'furniture kitchen')
def _():
    planks(1.9, .9, .045, 6, (0, 0, .72), 'pine', gap=.004)
    box(1.7, .74, .09, (0, 0, .63), 'white')
    for x in sides():
        for y in sides():
            lathe([(0, 0), (.025, 0), (.04, .05), (.03, .09), (.045, .22), (.05, .45), (.035, .52), (.05, .56), (0, .56)], (x*.8, y*.33, 0), 'white', 16)
            box(.1, .1, .12, (x*.8, y*.33, .54), 'white')


@asset('home', 'writing-desk-antique', HOME+' cinematic-choice-adventure', 'furniture office study')
def _():
    w = 'mahogany'
    box(1.3, .65, .035, (0, 0, .74), w)
    box(1.1, .48, .004, (0, -.02, .774), 'leather#2f4f3c')
    for s in sides():
        box(.36, .58, .66, (s*.44, 0, .08), w)
        box(.39, .61, .08, (s*.44, 0, 0), w)
        for i in range(3):
            box(.31, .02, .18, (s*.44, -.295, .12+i*.205), w)
            torus(.03, .004, (s*.44, -.315, .2+i*.205), 'brass', axis='y', seg=14, seg2=6)
    box(.52, .02, .1, (0, -.29, .63), w)
    box(.28, .2, .003, (-.1, -.05, .779), 'paper', (0, 0, 6))
    cyl(.03, .045, (.32, .16, .778), 'gloss#1a2a4a')
    tube([(.32, .16, .81), (.36, .18, .9), (.42, .2, .98)], [.0025, .002], 'paper', 5)
    leaf(.14, .035, (.345, .172, .88), 'paper', (0, -52, 20), t=.001)


@asset('home', 'bean-bag-purple', HOME+' tap-rhythm', 'seat lounge')
def _():
    c = 'leather#6a3f8c'
    lathe([(0, 0), (.36, 0), (.46, .08), (.46, .2), (.36, .38), (.2, .55), (.07, .66), (0, .67)], m=c, seg=36, sm=4, flute=(6, .025))
    for i in ring(6):
        tube([(.375, 0, .015), (.482, 0, .1), (.478, 0, .2), (.38, 0, .38), (.215, 0, .55), (.06, 0, .665)], .006, 'leather#4f2c6b', 5, 4)
    cyl(.05, .02, (0, 0, .665), 'leather#4f2c6b')


# ---- play
def seams(r, curves, m, w=.0015):
    for q in curves:
        q = np.asarray(q, float)
        tube(q/np.linalg.norm(q, axis=1)[:, None]*r, w, m, 5, 0, True)


CT = np.linspace(0, TAU, 48, endpoint=False)


@asset('play', 'basketball-ball', 'basketball arcade-racer', 'ball sport')
def _():
    ball(.12, m='rubber#d86f2a', seg=36, rows=24)
    o = 0*CT
    seams(.1202, [np.c_[np.cos(CT), np.sin(CT), o], np.c_[np.cos(CT), o, np.sin(CT)]]+[np.c_[o+s*.55, .84*np.cos(CT)*(1-.25*np.sin(CT)**2), .84*np.sin(CT)] for s in sides()], 'black', .0018)


@asset('play', 'baseball-ball', 'team-sports-sim', 'ball sport')
def _():
    ball(.037, m='plastic#f3efe4', seg=30, rows=20)
    q = np.c_[np.cos(CT)+.35*np.cos(3*CT), np.sin(CT)-.35*np.sin(3*CT), np.sin(2*CT)]
    seams(.0371, [q], 'gloss#d8c8b8', .0004)
    f = spline(q, 2, True)
    f = f/np.linalg.norm(f, axis=1)[:, None]*.0372
    d = np.roll(f, -1, 0)-f
    for p, t in zip(f, d):
        n = p/np.linalg.norm(p)
        u = np.cross(n, t/np.linalg.norm(t))
        for s in sides():
            rod(p, p*1.0+u*s*.0027+t*.35, .0004, 'cloth#c42a2a', seg=4)


@asset('play', 'american-football', 'team-sports-sim', 'ball gridiron sport')
def _():
    with at(rot=(0, 90, 0)):
        lathe([(0, -.14), (.02, -.13), (.055, -.09), (.082, -.03), (.085, 0), (.082, .03), (.055, .09), (.02, .13), (0, .14)], m='rubber#84431f', seg=28, sm=4)
        for s in sides():
            lathe([(.0655, 0), (.0585, .011), (.0585, .0)], (0, 0, .074) if s > 0 else (0, 0, -.074), 'white', 28, rot=(0, 0 if s > 0 else 180, 0))
    box(.1, .004, .003, (0, 0, .0845), 'white')
    for i in range(8):
        box(.004, .024, .004, (-.042+i*.012, 0, .084), 'white')


@asset('play', 'bowling-set', 'party-minigames', 'ball pins sport')
def _():
    k = 0
    for r in range(4):
        for i in range(r+1):
            with at((i-r/2)*.305, r*.264, 0):
                lathe([(0, 0), (.026, 0), (.036, .04), (.06, .115), (.05, .19), (.024, .25), (.023, .275), (.032, .33), (.022, .372), (0, .381)], m='gloss#f4f2ea', seg=16, sm=2)
                for z in (.247, .27):
                    torus(.0238, .0032, (0, 0, z), 'gloss#c8282a', seg=16, seg2=5)
    ball(.108, (-.15, -.65, .108), 'gloss#243f8f', seg=30, rows=20)
    for x, z in ((0, .015), (.025, .008), (.012, -.02)):
        ball(.011, (-.15+x-.02, -.65-.09, .168+z), 'black', s=(1, .8, .8), seg=10, rows=7)


@asset('play', 'golf-bag-clubs', 'golf-and-mini-golf', 'sport equipment')
def _():
    with at(0, 0, 0, (-10, 0, 0)):
        lathe([(0, 0), (.12, 0), (.125, .03), (.115, .1), (.12, .75), (.135, .8), (.13, .86), (.115, .86), (.11, .7), (0, .7)], m='leather#2f5a45', seg=22)
        box(.17, .08, .3, (0, -.13, .16), 'cloth#e8e0cc', b=.03)
        box(.1, .06, .16, (0, -.125, .52), 'cloth#e8e0cc', b=.025)
        tube([(.12, 0, .74), (.24, -.02, .6), (.22, 0, .35), (.11, 0, .2)], .014, 'leather#1d1d20', 7, flat=2)
        for i in range(8):
            a, r = i*2.4, .07*math.sqrt((i+.5)/8)
            x, y, h = r*math.cos(a), r*math.sin(a), rand(.98, 1.18)
            rod((x, y, .6), (x*1.3, y*1.3, h), .005, 'chrome', seg=7)
            if i % 3:
                extr([(-.01, -.02), (.06, -.03), (.065, .02), (.0, .015)], .014, (x*1.3, y*1.3, h), 'chrome', rot=(0, 0, i*50), b=.003)
            else:
                ball(.045, (x*1.3+.02, y*1.3, h+.01), 'gloss#1b1b20', s=(1.1, .9, .65), seg=14, rows=9)
    for s in sides():
        rod((s*.05, .08, .72), (s*.22, .42, 0), .008)


@asset('play', 'hockey-stick-puck', 'team-sports-sim', 'ice sport')
def _():
    with at(0, 0, .0, (0, 0, 0)):
        extr([(-.015, .06), (.015, .06), (.52, 1.42), (.49, 1.43)], .022, m='gloss#c4302a', b=.004)
        tube([(0, 0, .07), (-.05, 0, .035), (-.16, -.008, .035), (-.29, -.035, .04)], [.034, .035, .037, .033], 'black', 12, 5, flat=.2)
        for i in range(12):
            t = .7+i*.024
            box(.036, .026, .02, (.51*t, 0, .06+1.365*t), 'rubber', (0, 20, 0), c=True)
    cyl(.038, .025, (-.2, -.16, 0), 'rubber', seg=28)


@asset('play', 'boxing-gloves-red', 'boxing-and-combat-sports 3d-fighting', 'sport equipment')
def _():
    for s in sides():
        with at(s*.1, 0, .0, (0, 0, s*12)):
            sdf([((0, 0, .1), (0, -.01, .2), .062, .078, '#c4231f'), ((0, -.05, .22), None, (.07, .06, .06), 0, '#c4231f'), ((-s*.075, -.04, .1), (-s*.075, -.095, .19), .03, .027, '#b01d1a')], .008, 34, 'gloss')
            cyl(.056, .08, (0, 0, 0), 'plastic#f0ebe0', seg=22)
            torus(.057, .006, (0, 0, .08), 'gloss#a01a18', seg=22, seg2=6)
            for i in range(3):
                rod((-.02, .056, .015+i*.02), (.02, .056, .03+i*.02), .002, 'white', seg=5)


@asset('play', 'trophy-cup-gold', 'team-sports-sim arcade-racer platform-fighter', 'award prize')
def _():
    lathe([(0, 0), (.09, 0), (.09, .06), (.075, .07), (0, .07)], m='gloss#1b1a1e', seg=8, soft=20)
    box(.08, .01, .03, (0, -.083, .018), 'gold')
    lathe([(0, 0), (.05, 0), (.045, .012), (.015, .03), (.012, .06), (.024, .075), (.014, .09), (.03, .11), (.075, .17), (.088, .26), (.093, .265), (.084, .265), (.07, .175), (0, .125)], (0, 0, .07), 'gold', 36, sm=2)
    for s in sides():
        tube([(s*.082, 0, .3), (s*.13, 0, .32), (s*.14, 0, .27), (s*.1, 0, .22), (s*.068, 0, .215)], [.006, .008, .008, .006, .004], 'gold', 8)
    extr(star(5, .03, .013), .006, (0, -.083, .285), 'silver', rot=(-10, 0, 0))


@asset('play', 'surfboard-tropical', 'skate-and-extreme-sports', 'sport beach')
def _():
    def f(o, z0):
        def g(u, v):
            y = -math.cos(math.pi*u)
            w = .26*max(0, 1-(abs(y+.08)/(1.08 if y > -.08 else .92))**2.6)**.6
            x = (v*2-1)*w
            return x, y, .12+.09*max(0, -y-.45)**1.5+o*(1-(2*v-1)**2)**.5*min(1, w/.12)
        return g
    for o, c in ((.03, 'gloss#f2e8d2'), (-.028, 'gloss#2f9aa0')):
        sheet(f(o, 0), 40, 12, c, 0, soft=80) if o > 0 else sheet(lambda u, v: f(o, 0)(u, 1-v), 40, 12, c, 0, soft=80)
    for k, c in ((-.13, 'gloss#e2563a'), (.13, 'gloss#f0a83a')):
        sheet(lambda u, v: tuple(np.array(f(.03, 0)(.04+.92*u, .5+k+.09*(v-.5)))+[0, 0, .0012]), 30, 1, c, 0)
    for s in (-1, 0, 1):
        extr([(0, 0), (.1, 0), (.13, -.1), (.08, -.09)], .008, (s*.09, .72 if s else .8, .105), 'black', 'yz')


@asset('play', 'dartboard-classic', 'party-minigames table-sports', 'pub game')
def _():
    with at(0, 0, .23, (90, 0, 0)):
        cyl(.228, .035, (0, 0, -.036), 'black', seg=48)
        for i in range(20):
            for r0, r1, c in ((.016, .099, 0), (.099, .107, 1), (.107, .162, 0), (.162, .17, 1)):
                a = i*18-9
                m = (('cloth#17171a', 'cloth#e8dcc0'), ('cloth#c42a26', 'cloth#2a7a44'))[c][i % 2]
                extr(np.vstack([arc(r1, a, a+18, 4), arc(r0, a+18, a, 4)]), .003, m=m, plane='xy', b=0)
        cyl(.016, .0035, m='cloth#2a7a44')
        cyl(.007, .004, m='cloth#c42a26')
        for r in (.016, .099, .107, .162, .17):
            torus(r, .0008, (0, 0, .0035), 'steel', seg=48, seg2=4)
        for x, y in ((.02, .1), (-.01, .09), (.004, .003)):
            cyl(.0035, .05, (x, y, .02), 'brass', seg=10)
            rod((x, y, .002), (x, y, .13), .0012, seg=5)
            for a in (0, 90):
                box(.03, .0006, .03, (x, y, .1), 'plastic#c42a26', (0, 0, a), b=0)


# ---- military firearms
GN = WAR+' battle-royale'
for name, words, kw in (
    ('sniper-rifle-bolt', 'gun marksman', dict(rec=(.24, .05, .034), barrel=(.62, .0095), stock='wood', mag=(.05, .05, 0), guard=.3, fm='wood#4f5238', scope=(.3, .02), bipod=True, muzzle=(.015, .06, 'darksteel'), gripped=False)),
    ('shotgun-pump', 'gun', dict(rec=(.2, .06, .038), barrel=(.5, .012), stock='wood', mag=None, guard=.1, fm='walnut', pump=True, gripped=False)),
    ('shotgun-double-barrel', 'gun hunting horror', dict(rec=(.12, .055, .045), barrel=(.6, .012), stock='wood', mag=None, guard=.22, fm='mahogany', twin=True, gripped=False)),
    ('submachine-gun-compact', 'gun smg', dict(rec=(.24, .06, .036), barrel=(.09, .008), stock='wire', mag=(.17, .03, 0), guard=.088, muzzle=(.017, .117, 'black'))),
    ('tommy-gun-drum', 'gun smg gangster 1920s', dict(rec=(.26, .055, .036), barrel=(.28, .0095), stock='wood', mag=(.1, .05, 0), drum=True, guard=.16, fm='walnut', muzzle=(.014, .04, 'darksteel'))),
    ('light-machine-gun', 'gun lmg heavy', dict(rec=(.32, .075, .05), barrel=(.46, .013), stock='fixed', mag=(.12, .1, 0), guard=.2, bipod=True, muzzle=(.018, .06, 'darksteel'))),
    ('assault-rifle-wood', 'gun', dict(rec=(.26, .06, .036), barrel=(.32, .009), stock='wood', mag=(.2, .055, 18), guard=.16, fm='wood#8a4f2a'))):
    asset('military', name, GN, 'weapon firearm '+words)(lambda kw=kw: gun(**kw))


@asset('military', 'pistol-service', GN+' stealth-action', 'weapon handgun sidearm')
def _():
    box(.026, .18, .028, (0, 0, .0), 'darksteel', b=.004)
    for i in range(7):
        for s in sides():
            box(.0015, .003, .02, (s*.0132, .055+i*.005, .004), 'black', b=0)
    pipe(.0075, .0048, .008, (0, -.092, .016), 'steel', 14, axis='y')
    box(.024, .15, .016, (0, .008, -.015), 'black', b=.003)
    extr([(.03, -.012), (.082, -.012), (.1, -.118), (.05, -.122)], .027, m='black', plane='yz', b=.006)
    for i in range(6):
        box(.028, .026, .003, (0, .064+i*.0028, -.045-i*.011), 'rubber', (-9, 0, 0), b=0)
    tube([(0, .032, -.015), (0, .03, -.045), (0, -.012, -.045), (0, -.018, -.015)], .003, 'black', 6)
    box(.005, .006, .02, (0, .015, -.034), 'steel')
    box(.004, .005, .005, (0, -.08, .027), 'steel')
    for s in sides():
        box(.004, .006, .006, (s*.004, .08, .027), 'steel')


@asset('military', 'revolver-frontier', 'open-world-crime-sandbox rail-shooter military-fps', 'weapon handgun western cowboy')
def _():
    cyl(.0085, .15, (0, -.1, .018), 'darksteel', axis='y', seg=16)
    pipe(.0088, .0055, .006, (0, -.177, .018), 'steel', 16, axis='y')
    cyl(.004, .11, (.006, -.08, .004), 'darksteel', axis='y', seg=8)
    extr([(-.03, -.012), (.045, -.012), (.055, .0), (.05, .034), (-.03, .034), (-.03, .027), (.02, .027), (.02, -.004), (-.03, -.004)], .018, m='darksteel', plane='yz', b=.002)
    with node('cylinder', 0, -.004, .012):
        cyl(.0185, .042, m='steel', axis='y', seg=24)
        for i in ring(6, .0185, 30, 'y'):
            cyl(.0035, .03, (0, -.004, 0), 'darksteel', axis='y', seg=8)
        for i in ring(6, .0115, 0, 'y'):
            cyl(.0042, .0425, m='black', axis='y', seg=10)
    extr(spline([(.03, -.008), (.055, .012), (.07, -.02), (.1, -.075), (.095, -.095), (.065, -.09), (.045, -.045)], 4, True), .024, m='walnut', plane='yz', b=.006)
    tube([(0, .032, -.01), (0, .028, -.036), (0, -.004, -.034), (0, -.01, -.01)], .0025, 'darksteel', 6)
    box(.004, .005, .02, (0, .014, -.03), 'steel')
    extr([(0, 0), (.012, 0), (.026, .02), (.018, .024)], .006, (0, .042, .024), 'steel', 'yz')
    box(.002, .01, .008, (0, -.165, .026), 'steel')


@asset('military', 'rocket-launcher', GN+' vehicular-combat', 'weapon explosive heavy')
def _():
    g = 'enamel#59603c'
    pipe(.045, .038, 1.0, (0, 0, 0), g, 24, axis='y')
    pipe(.058, .04, .12, (0, .52, 0), 'black', 24, axis='y')
    lathe([(0, 0), (.036, 0), (.055, .06), (.05, .14), (.012, .26), (.008, .3), (0, .3)], (0, -.5, 0), 'enamel#7a3a2a', 20, rot=(90, 0, 0))
    torus(.045, .006, (0, -.5, 0), 'gunmetal', axis='y', seg=24, seg2=6)
    for y in (-.12, .12):
        extr([(y, -.04), (y+.045, -.04), (y+.07, -.15), (y+.03, -.155)], .03, m='black', plane='yz', b=.006)
    tube([(0, .115, -.045), (0, .11, -.085), (0, .05, -.085), (0, .045, -.045)], .004, 'gunmetal', 6)
    box(.07, .16, .03, (0, .3, -.07), 'walnut', b=.01)
    box(.03, .1, .05, (-.05, -.06, .03), 'black')
    cyl(.02, .1, (-.065, -.06, .065), 'black', axis='y')
    cyl(.016, .102, (-.065, -.06, .065), 'gloss#3a5aa8', axis='y')
    for y in (-.3, .2):
        torus(.047, .005, (0, y, 0), 'gunmetal', axis='y', seg=24, seg2=6)


# ---- houses
HS = 'life-sim city-builder open-world-crime-sandbox tycoon'
for name, words, kw in (
    ('bungalow-suburban', 'suburb home porch', dict(w=9, d=7, wall='wood#dfe6ea', rm='tile#4f565f', rh=2.4, porch=True, win=4, chimney=2.6)),
    ('townhouse-brick', 'terrace city home', dict(w=5.5, d=7, floors=3, wall='brick', roof='mansard', rm='tile#4a5260', rh=2.2, win=3, dx=-1.7, wm=(.85, 1.35), base='concrete')),
    ('villa-mediterranean', 'coast home', dict(w=11, d=8, floors=2, wall='plaster#f0dcb8', roof='hip', rm='tile#b8613a', rh=2.0, win=5, shutters='enamel#3f7a86', trim='plaster#faf3e4', dm='wood#3f5a6b', over=.5)),
    ('farmhouse-white', 'country rural home', dict(w=10, d=7, floors=2, wall='wood#eeeae0', rm='tile#7a3f35', rh=3.0, porch=True, win=5, chimney=-3.5, shutters='enamel#2f4f3f')),
    ('house-garage-family', 'suburb home', dict(w=12, d=8, floors=1, h=3.0, wall='brick#b98a68', rm='tile#5a4a42', rh=2.8, win=5, garage=True, dx=-.6, chimney=-4)),
    ('cottage-stone-thatched', 'village storybook home', dict(w=7, d=5, wall='stone#b3a78f', rm='straw#a58a52', rh=3.0, win=3, trim='oak', lit=True, chimney=2.3, over=.6, wm=(.8, .9), bars=(1, 2))),
    ('manor-georgian', 'mansion estate home', dict(w=15, d=9, floors=3, h=3.0, wall='brick#a8644a', roof='hip', rm='tile#4a4f58', rh=2.6, win=7, base='stone', chimney=5, bars=(1, 1), wm=(1.05, 1.5), side=1)),
    ('haunted-house', 'horror mansion halloween', dict(w=8, d=7, floors=2, h=3.2, wall='wood#5a5864', roof='mansard', rm='tile#2f2c38', rh=2.8, win=3, trim='wood#3a3744', dm='ebony', lit=True, porch=True, chimney=2.6, wm=(.9, 1.6)))):
    def mk(name=name, kw=kw):
        t = house(**kw)
        if name == 'villa-mediterranean':
            with at(-3.5, -4.9, 0):
                box(3.2, 1.8, .3, m='stone')
                for s in sides():
                    lathe([(0, 0), (.16, 0), (.13, .15), (.12, 2.3), (.18, 2.45), (0, 2.45)], (s*1.35, -.7, .3), 'plaster#faf3e4', 14)
                box(3.2, 1.8, .2, (0, 0, 2.75), 'plaster#faf3e4')
                for i in range(9):
                    lathe([(0, 0), (.06, 0), (.09, .2), (.04, .42), (.07, .6), (0, .6)], (-1.45+i*.36, -.8, 2.95), 'plaster#faf3e4', 8)
                box(3.2, .16, .1, (0, -.8, 3.55), 'plaster#faf3e4')
        elif name == 'manor-georgian':
            for x in (-1.6, -.75, .75, 1.6):
                lathe([(0, 0), (.24, 0), (.2, .2), (.17, 5.2), (.26, 5.45), (0, 5.45)], (x, -5.5, .35), 'white', 16)
            box(4.2, 1.5, .5, (0, -5.1, 5.8), 'white')
            gable(4.2, 1.5, 1.2, (0, -5.1, 6.3), 'tile#4a4f58', None, .1, .1, (0, 0, 0))
            extr([(-2.1, 0), (2.1, 0), (0, 1.1)], .2, (0, -5.8, 6.3), 'white')
            box(4.4, 1.9, .3, (0, -5.4, 0), 'stone')
        elif name == 'haunted-house':
            with at(-3.4, -2.9, 0):
                box(2.4, 2.4, 9.2, (0, 0, .3), 'wood#5a5864')
                hip(2.4, 2.4, 3.6, (0, 0, 9.5), 'tile#2f2c38', .25)
                for z in (4.6, 7.4):
                    window(.9, 1.4, (0, -1.2, z), frame='wood#3a3744', lit='glow#e8c04a*.6')
                rod((0, 0, 13), (0, 0, 14.2), .03, 'blackiron')
        elif name == 'cottage-stone-thatched':
            for x in (-3.2, -2.6, 1.3, 3.1):
                blob(.35, (x, -2.8, .25), 'leaf', (1, .7, .8), n=.2, freq=5, tint=('#3f6a2e', '#8fb84f'))
                for k in range(4):
                    ball(.05, (x+rand(-.25, .25), -3.05, .3+rand(0, .22)), pick('leaf#e06a8a', 'leaf#f0d04a', 'leaf#ffffff'), seg=6, rows=4)
    asset('buildings', name, HS+(' survival-horror' if 'haunt' in name else ''), 'house '+words)(mk)


@asset('buildings', 'modernist-house', HS, 'house villa contemporary glass home')
def _():
    w = 'plaster#f2f0ea'
    box(14, 9, .3, m='concrete')
    box(6, 7, 3, (-3, .5, .3), w)
    box(5, .1, 2.6, (2.6, -2.4, .4), 'gloss#2c4654')
    box(5.4, 5, 2.9, (2.6, .2, .3), 'gloss#2c4654')
    box(13, 8, .35, (0, .3, 3.3), 'white')
    box(8.5, 6, 2.8, (1.6, 1.0, 3.65), 'wood#8a5f3a')
    box(7.4, .12, 2.1, (1.6, -2.0, 4.0), 'gloss#2c4654')
    for i in range(6):
        box(.07, .16, 2.1, (-2.1+i*1.48, -2.02, 4.0), 'black')
        box(.07, .14, 2.8, (.1+i*1.0, -2.45, .35), 'black')
    box(9.3, 7, .3, (1.6, .8, 6.45), 'white')
    box(4.0, 3.4, .06, (-4.3, -1.6, 3.65), 'wood#a8845a')
    for i in range(5):
        box(.05, .05, .9, (-6.2+i*.95, -3.4, 3.65), 'steel')
    box(4.0, .06, .05, (-4.3, -3.4, 4.55), 'steel')
    door(1.1, 2.3, (-1.2, -3.0, .3), m='walnut', panels=1, frame='black')
    window(2.4, 1.2, (-4.2, -3.0, 1.3), frame='black', bars=(1, 0))
    box(3.6, 2.2, .12, (4.8, -5.2, 0), 'concrete')
    box(3.2, 1.8, .13, (4.8, -5.2, 0), 'liquid#3fa8c8')


@asset('buildings', 'log-cabin-forest', HS+' survival-crafting', 'house woods rustic')
def _():
    w, d = 6.4, 5
    box(w+.5, d+.5, .35, m='stone')
    for k in range(10):
        z = .5+k*.27
        for s in sides():
            cyl(.145, w+.7, (0, s*d/2, z), 'wood#8a5f3a', axis='x', seg=12)
            cyl(.145, d+.7, (s*w/2, 0, z+.135), 'wood#8a5f3a', axis='y', seg=12)
    box(w-.1, d-.1, 2.7, (0, 0, .35), 'wood#6b4527')
    gable(w, d, 2.4, (0, 0, 3.1), 'tile#5a4a3a', 'wood#8a5f3a', .6, .14)
    door(1.0, 2.0, (0, -d/2-.1, .35), t=.14)
    for x in sides():
        window(1.0, .95, (x*2.0, -d/2-.12, 1.35), frame='oak', lit='glow#ffcf7a*.5', t=.12)
    rock(1.3, 1.1, 6.4, (-w/2-.5, .6, 0), 'stone', cuts=30)
    box(.9, .7, .9, (-w/2-.5, .6, 5.6), 'stone')
    for i in range(3):
        for j in range(5-i):
            cyl(.12, .7, (w/2+.7, -1.2+j*.25+i*.125, .12+i*.21), 'bark', axis='x', seg=10)


# ---- animals
AN = 'open-world-adventure farming-sim virtual-pet'
for name, words, gen, kw in (
    ('horse-chestnut', 'mount farm ride', AN+' open-world-rpg', dict(L=1.5, H=1.5, body=.27, chest=.27, neck=(.34, .52), head=(.12, .42), leg=.06, coat='#7a4425', sock='#3a2418', tail=('bushy', .75), ears=('point', .15), mane=('fur#2a1a12', .3), snout=.085, belly='#7a4425', hoof='#1f1814', k=.02, eye=.02)),
    ('cow-dairy', 'cattle farm milk', AN, dict(L=1.6, H=1.35, body=.33, neck=(.32, .12), head=(.14, .32), leg=.065, coat='#f0ece4', sock='#f0ece4', tail=('thin', .8), ears=('side', .2), horns=('bone', ((.6, .2, .8), (1.2, .0, 1.2), (1.1, -.3, 1.7)), .025), snout=.1, belly='#e8b8a8', hoof='#2a2420', belly_drop=.06, spots=('fur#1f1b1a', 14, .19), nose='#5a3a34')),
    ('pig-pink', 'farm', AN, dict(L=1.0, H=.72, body=.24, neck=(.16, .02), head=(.14, .24), leg=.05, coat='#e8a598', belly='#efb8ac', tail=('stub', .035), ears=('side', .13), snout=.065, hoof='#5a3f3a', m='skin', nose='#a85a58')),
    ('sheep-woolly', 'farm wool lamb', AN, dict(L=.95, H=.8, body=.25, neck=(.2, .2), head=(.085, .2), leg=.036, coat='#ece6d8', sock='#2f2926', belly='#2f2926', tail=('stub', .06), ears=('side', .12), snout=.05)),
    ('red-fox', 'forest wild', AN+' stealth-action', dict(L=.72, H=.42, body=.095, neck=(.13, .15), head=(.075, .17), leg=.026, coat='#cc6426', belly='#f2e8dc', sock='#2c201c', tail=('bushy', .42), ears=('point', .1), snout=.028, eye=.012)),
    ('grey-wolf', 'forest enemy wild', AN+' survival-crafting', dict(L=1.1, H=.82, body=.16, chest=.19, neck=(.24, .16), head=(.11, .27), leg=.045, coat='#7f8186', belly='#cfcac0', tail=('bushy', .5), ears=('point', .13), snout=.05, eye=.016)),
    ('red-deer-stag', 'forest wild antlers', AN+' survival-crafting', dict(L=1.3, H=1.25, body=.21, neck=(.28, .5), head=(.09, .3), leg=.042, coat='#8f5f38', belly='#cbb193', tail=('stub', .07), ears=('side', .16), snout=.055, hoof='#2a201a', k=.02,
     horns=('bone#a08a68', ((.5, .3, .8), (1.6, 1.6, 3.4), (3.0, .6, 6.2)), .024))),
    ('brown-bear', 'forest enemy wild grizzly', AN+' survival-crafting', dict(L=1.5, H=1.15, body=.36, neck=(.36, .1), head=(.19, .36), leg=.11, coat='#5e4028', belly='#6b4a30', sock='#3f2a1c', tail=('stub', .07), ears=('round', .14), snout=.095, hump=.22)),
    ('lion-male', 'savanna wild cat', AN+' survival-crafting', dict(L=1.45, H=1.05, body=.22, neck=(.3, .2), head=(.16, .28), leg=.07, coat='#c99a55', belly='#e2c594', tail=('thin', .85), ears=('round', .12), snout=.085, nose='#4a2a22')),
    ('african-elephant', 'savanna wild giant', AN+' tycoon', dict(L=2.8, H=2.9, body=.85, neck=(.6, .1), head=(.5, .55), leg=.23, coat='#85807a', tail=('thin', 1.2), ears=('big', 1.35), snout=.26, m='leather', k=.03, eye=.045, tusk=False))):
    def animal(name=name, kw=kw):
        quadruped(**kw)
        H, L, b = kw['H'], kw['L'], kw['body']
        if name == 'sheep-woolly':
            for i in range(46):
                a, y = rand(-1.7, 1.7), rand(-.34, .36)
                blob(rand(.085, .12), (b*math.sin(a)*.92, y, H-b+b*math.cos(a)*.86), 'fur#f1ecdf', n=.14, freq=6, sub=1)
        elif name == 'lion-male':
            n1 = np.array((0, -L*.36-.3, H-b*.95+b*.45+.2))
            for i in range(64):
                a = i*2.4
                r = .13+.12*(i/64)
                p = n1+[r*math.sin(a), .1+.2*(i/64), r*math.cos(a)-.02]
                d = np.array([math.sin(a), .75, math.cos(a)-.35])*.17
                tube([p-d*.3, p+d*.5, p+d*1.3+[0, 0, -.05]], [.045, .05, .004], 'fur'+pick('#7a4a24', '#6a3d1e', '#8f5a2c'), 6, 2)
            ball(.05, (0, L*.31+b*.8+.29, .13), 'fur#5a3820', s=(1, 1, 1.5), seg=10, rows=7)
        elif name == 'red-deer-stag':
            n1 = np.array((0, -L*.36-.28, H-b*.95+b*.45+.5))
            for s in sides():
                for f, dy, dz in ((.35, -.22, .14), (.6, -.18, .2), (.85, -.06, .22), (1, .16, .12)):
                    q = spline([(.045, .027, .072), (.144, .144, .306), (.27, .054, .558)], 10)
                    c = q[int(f*(len(q)-1))]*[s, 1, 1]+n1
                    tube([c, c+[s*.05, dy*.6, dz*.45], c+[s*.04, dy, dz]], [.014, .011, .002], 'bone#a08a68', 6)
        elif name == 'african-elephant':
            n1 = np.array((0, -L*.36-.6, H-b*.95+b*.45+.1))
            tube([n1+[0, -.45, -.1], n1+[0, -.85, -.5], n1+[0, -.9, -1.2], n1+[0, -.85, -1.8], n1+[0, -1.05, -2.1]], [.27, .2, .15, .11, .09], 'leather#85807a', 16)
            for s in sides():
                tube([n1+[s*.24, -.55, -.35], n1+[s*.33, -.95, -.75], n1+[s*.3, -1.4, -.7]], [.07, .055, .01], 'bone', 10)
        elif name == 'pig-pink':
            n1 = np.array((0, -L*.36-.16, H-b*.95+b*.45+.02))
            cyl(.066, .035, tuple(n1+[0, -.3, -.075]), 'skin#d88a80', axis='y', seg=18)
            for s in sides():
                ball(.013, tuple(n1+[s*.024, -.317, -.075]), 'black', s=(.8, .3, 1.2), seg=8, rows=5)
            tube([(.03*math.sin(t*3), .5+.022*t, .52+.03*math.cos(t*3)) for t in np.linspace(0, 4, 14)], [.013, .008], 'skin#e8a598', 6, 2)
    asset('creatures', name, gen, 'animal '+words)(animal)
